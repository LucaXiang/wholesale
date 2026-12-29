use crate::api::AppState;
use crate::api::error::ApiError;
use crate::dto::Claims;
use axum::{
    Extension,
    extract::{Request, State},
    http::header::AUTHORIZATION,
    middleware::Next,
    response::Response,
};

/// Extract and validate JWT from Authorization header
pub async fn auth_middleware(
    State(app_state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok());

    let token = auth_header
        .and_then(|h| h.strip_prefix("Bearer "))
        .ok_or(ApiError::Unauthorized)?;

    let claims = authenticate(&app_state, token).await?;
    // Insert claims into request extensions for use in handlers
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

/// Middleware to require admin permission ("*")
pub async fn require_admin(
    Extension(claims): Extension<Claims>,
    req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if claims.has_permission("*") {
        Ok(next.run(req).await)
    } else {
        Err(ApiError::Forbidden("Requires admin permission".to_string()))
    }
}

/// Helper function to check permission in handlers
///
/// # Example
/// ```ignore
/// pub async fn list_categories(
///     Extension(claims): Extension<Claims>,
///     State(pool): State<PgPool>,
/// ) -> Result<Json<Vec<CategoryResponse>>, ApiError> {
///     check_permission(&claims, "categories:read")?;
///     // ... handler logic
/// }
/// ```
pub fn check_permission(claims: &Claims, required: &str) -> Result<(), ApiError> {
    if claims.has_permission(required) {
        Ok(())
    } else {
        Err(ApiError::Forbidden(format!(
            "Requires permission: {}",
            required
        )))
    }
}

/// Extract claims from request extensions
pub fn extract_claims(req: &Request) -> Result<Claims, ApiError> {
    req.extensions()
        .get::<Claims>()
        .cloned()
        .ok_or(ApiError::Unauthorized)
}

pub async fn authenticate(app_state: &AppState, token: &str) -> Result<Claims, ApiError> {
    let auth_service = &app_state.auth_service;
    let claims = auth_service.validate_token(token)?;

    sqlx::query("SELECT 1 FROM sessions WHERE id=$1 AND user_id=$2 AND expires_at > now()")
        .bind(claims.jti)
        .bind(claims.sub)
        .fetch_optional(&app_state.pool)
        .await?
        .ok_or(ApiError::Unauthorized)?;

    Ok(claims)
}
