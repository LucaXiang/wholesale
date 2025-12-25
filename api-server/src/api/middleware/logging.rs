use axum::{
    extract::{Request, MatchedPath},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use std::time::Instant;

/// Middleware to log HTTP requests with timing information
///
/// Logs:
/// - HTTP method and URI
/// - Matched route pattern
/// - Response status code
/// - Request duration
/// - Client IP (if available)
pub async fn request_logging_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let start = Instant::now();
    let method = req.method().clone();
    let uri = req.uri().clone();

    // Extract matched path (route pattern) if available
    let matched_path = req
        .extensions()
        .get::<MatchedPath>()
        .map(|mp| mp.as_str().to_owned());

    // Extract client IP from headers or connection info (before moving req)
    let client_ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(String::from)
        .or_else(|| {
            req.headers()
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(String::from)
        })
        .unwrap_or_else(|| "unknown".to_string());

    // Log request start
    tracing::debug!(
        method = %method,
        uri = %uri,
        client_ip = %client_ip,
        "Incoming request"
    );

    // Process request
    let response = next.run(req).await;

    // Calculate duration
    let duration = start.elapsed();
    let status = response.status();

    // Log based on status code
    match status.as_u16() {
        400..=499 => {
            tracing::warn!(
                method = %method,
                uri = %uri,
                route = matched_path.as_deref().unwrap_or("unknown"),
                status = status.as_u16(),
                duration_ms = duration.as_millis(),
                client_ip = %client_ip,
                "Request completed with client error"
            );
        }
        500..=599 => {
            tracing::error!(
                method = %method,
                uri = %uri,
                route = matched_path.as_deref().unwrap_or("unknown"),
                status = status.as_u16(),
                duration_ms = duration.as_millis(),
                client_ip = %client_ip,
                "Request completed with server error"
            );
        }
        _ => {
            tracing::info!(
                method = %method,
                uri = %uri,
                route = matched_path.as_deref().unwrap_or("unknown"),
                status = status.as_u16(),
                duration_ms = duration.as_millis(),
                client_ip = %client_ip,
                "Request completed"
            );
        }
    }

    Ok(response)
}

/// Middleware to add request ID to all logs within the request scope
pub async fn request_id_middleware(
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    use uuid::Uuid;

    // Generate or extract request ID
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(String::from)
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    // Store in request extensions for later use
    req.extensions_mut().insert(request_id.clone());

    // Create a span for this request
    let span = tracing::info_span!(
        "request",
        request_id = %request_id,
    );

    let _enter = span.enter();

    let mut response = next.run(req).await;

    // Add request ID to response headers
    response.headers_mut().insert(
        "x-request-id",
        request_id.parse().unwrap(),
    );

    Ok(response)
}
