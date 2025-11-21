use diesel::connection::{Instrumentation, InstrumentationEvent};
use std::time::Instant;

pub struct TracingInstrument {
    query_start: Option<Instant>,
}

impl TracingInstrument {
    pub const fn new() -> Self {
        Self { query_start: None }
    }
}

impl Instrumentation for TracingInstrument {
    #[allow(clippy::cognitive_complexity)]
    fn on_connection_event(&mut self, event: InstrumentationEvent<'_>) {
        match event {
            InstrumentationEvent::StartQuery { query, .. } => {
                self.query_start = Some(Instant::now());
                tracing::trace!(sql = %query, "Executing query");
            }
            InstrumentationEvent::FinishQuery { query, error, .. } => {
                let duration = self
                    .query_start
                    .take()
                    .map_or(0, |start| start.elapsed().as_millis());

                match error {
                    Some(e) => {
                        tracing::error!(sql = %query, duration_ms = %duration, error = %e, "Query failed");
                    }
                    None => {
                        tracing::trace!(sql = %query, duration_ms = %duration, "Query finished");
                    }
                }
            }
            InstrumentationEvent::CacheQuery { sql, .. } => {
                tracing::trace!(sql = %sql, "Using cached query");
            }
            _ => {}
        }
    }
}
