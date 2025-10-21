use eyre::{Result, WrapErr};
use komik_config::Config;
use opentelemetry::trace::{noop::NoopTracer, Tracer, TracerProvider};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::trace::Sampler;
use opentelemetry_sdk::Resource;
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::{filter::LevelFilter, layer::SubscriberExt, Layer, Registry};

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
/// `Result<()>` - Ok if initialization is successful, otherwise an error.
pub fn init(config: &Config) -> Result<()> {
    if let Some(ref otel_config) = config.open_telemetry {
        let service_name: &'static str = config.server.name.to_string().leak();

        let sampler = Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(
            otel_config.tracing_sample_rate,
        )));

        let resource = Resource::builder().with_service_name(service_name).build();

        let tracer_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .with_endpoint(otel_config.exporter_endpoint.as_str())
            .build()?;

        let tracer = opentelemetry_sdk::trace::SdkTracerProvider::builder()
            .with_sampler(sampler)
            .with_batch_exporter(tracer_exporter)
            .with_resource(resource)
            .build()
            .tracer(service_name);

        init_tracer(tracer, config)?;
    } else {
        init_tracer(NoopTracer::new(), config)?;
    }

    Ok(())
}

fn init_tracer<T>(tracer: T, config: &Config) -> Result<()>
where
    T: Tracer + Send + Sync + 'static,
    T::Span: Send + Sync,
{
    let env_filter = tracing_subscriber::EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .parse(config.server.log_level.as_deref().unwrap_or("info"))
        .wrap_err("Failed to parse EnvFilter from config")?;

    let subscriber = Registry::default()
        .with(OpenTelemetryLayer::new(tracer))
        .with(tracing_subscriber::fmt::layer().with_filter(env_filter));

    tracing::subscriber::set_global_default(subscriber)
        .wrap_err("Failed to set global tracing subscriber")?;

    Ok(())
}
