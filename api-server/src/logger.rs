use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

/// Initialize logging with structured output
/// Supports both pretty-printed (dev) and JSON (production) formats
pub fn init_logger(json_format: bool) {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        // Default log levels
        EnvFilter::new("info,api_server=debug,sqlx=warn,tower_http=debug")
    });

    let registry = tracing_subscriber::registry().with(env_filter);

    if json_format {
        // Production: JSON structured logs
        registry
            .with(
                fmt::layer()
                    .json()
                    .with_current_span(true)
                    .with_span_list(true)
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_thread_names(true)
                    .with_file(true)
                    .with_line_number(true),
            )
            .init();
    } else {
        // Development: Pretty-printed logs with colors
        registry
            .with(
                fmt::layer()
                    .with_target(true)
                    .with_thread_ids(false)
                    .with_thread_names(false)
                    .with_file(true)
                    .with_line_number(true)
                    .with_ansi(true),
            )
            .init();
    }

    tracing::info!(
        "Logger initialized (format: {})",
        if json_format { "JSON" } else { "pretty" }
    );
}
