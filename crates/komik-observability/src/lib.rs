use eyre::{Result, WrapErr};
use komik_config::Config;
use opentelemetry::{
    logs::{LoggerProvider, NoopLoggerProvider},
    trace::{noop::NoopTracer, Tracer, TracerProvider},
};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{trace::Sampler, Resource};
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::{filter::LevelFilter, layer::SubscriberExt, Registry};

pub struct OtelGuard {
    tracer: opentelemetry_sdk::trace::SdkTracerProvider,
    logger: opentelemetry_sdk::logs::SdkLoggerProvider,
}

impl Drop for OtelGuard {
    fn drop(&mut self) {
        if let Err(e) = self.tracer.shutdown() {
            eprintln!("Failed to shut down gracefully tracer: {e:?}");
        }

        if let Err(e) = self.logger.shutdown() {
            eprintln!("Failed to shut down gracefully logger: {e:?}");
        }
    }
}

/// Initialize observability components such as tracing.
///
/// # Arguments
/// * `config` - A reference to the server configuration.
///
/// # Errors
///
/// Returns an error if the initialization fails.
/// # Returns
///
/// `Result<Option<OtelGuard>>` - Ok if initialization is successful, otherwise an error.
pub fn init(config: &Config) -> Result<Option<OtelGuard>> {
    let guard = if let Some(ref otel_config) = config.open_telemetry {
        let service_name = config.server.name.to_string();
        let exporter_endpoint = otel_config.exporter_endpoint.as_str();

        let resource = Resource::builder()
            .with_service_name(service_name.clone())
            .build();

        let tracer_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .with_endpoint(exporter_endpoint)
            .build()?;

        let tracer = opentelemetry_sdk::trace::SdkTracerProvider::builder()
            .with_sampler(Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(
                otel_config.tracing_sample_rate,
            ))))
            .with_batch_exporter(tracer_exporter)
            .with_resource(resource.clone())
            .build();

        let log_exporter = opentelemetry_otlp::LogExporter::builder()
            .with_tonic()
            .with_endpoint(exporter_endpoint)
            .build()?;

        let logger = opentelemetry_sdk::logs::SdkLoggerProvider::builder()
            .with_batch_exporter(log_exporter)
            .with_resource(resource)
            .build();

        init_tracer(tracer.tracer(service_name), &logger, config)?;
        Some(OtelGuard { tracer, logger })
    } else {
        init_tracer(NoopTracer::new(), &NoopLoggerProvider::new(), config)?;
        None
    };

    Ok(guard)
}

fn init_tracer<T, L>(tracer: T, logger: &L, config: &Config) -> Result<()>
where
    T: Tracer + Send + Sync + 'static,
    T::Span: Send + Sync,
    L: LoggerProvider + Send + Sync + 'static,
    L::Logger: Send + Sync,
{
    let env_filter = tracing_subscriber::EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .parse(config.server.log_level.as_deref().unwrap_or("info"))
        .wrap_err("Failed to parse EnvFilter from config")?;

    let subscriber = Registry::default()
        .with(env_filter)
        .with(OpenTelemetryLayer::new(tracer))
        .with(OpenTelemetryTracingBridge::new(logger))
        .with(tracing_subscriber::fmt::layer());

    tracing::subscriber::set_global_default(subscriber)
        .wrap_err("Failed to set global tracing subscriber")?;

    Ok(())
}
