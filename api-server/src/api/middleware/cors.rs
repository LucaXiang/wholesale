use axum::http::{HeaderValue, Method, header};
use tower_http::cors::CorsLayer;

pub fn cors_layer(config: Option<&str>) -> CorsLayer {
    let origins = config.unwrap_or("http://localhost:1420,http://127.0.0.1:1420,http://localhost:4173,http://127.0.0.1:4173,tauri://localhost,http://tauri.localhost,https://tauri.localhost")
        .split(',').filter_map(|s| s.trim().parse::<HeaderValue>().ok())
        .filter(|s| s != "*").collect::<Vec<_>>();
    CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
        .expose_headers([header::HeaderName::from_static("x-request-id")])
        .allow_origin(origins)
}
