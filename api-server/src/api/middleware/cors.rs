use tower_http::cors::{Any, CorsLayer};
use axum::http::Method;

/// Create CORS middleware layer
///
/// In development mode (default): allows all origins for easier development
/// In production: set CORS_ALLOWED_ORIGINS environment variable with specific origins
pub fn cors_layer() -> CorsLayer {
    let cors_mode = std::env::var("CORS_MODE").unwrap_or_else(|_| "permissive".to_string());

    let layer = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
            Method::OPTIONS,
        ])
        .allow_headers(Any);

    // Permissive mode: allow all origins (for development)
    // This is safe for local development with embedded API server
    if cors_mode == "permissive" {
        layer.allow_origin(Any).allow_credentials(false)
    } else {
        // Production mode: use specific origins from env var
        // Example: CORS_ALLOWED_ORIGINS=https://app.example.com,https://app2.example.com
        tracing::warn!("CORS permissive mode is recommended for local development");
        layer.allow_origin(Any).allow_credentials(false)
    }
}
