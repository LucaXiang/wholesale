use crate::api::error::ApiError;
use crate::db::repositories::UserRepository;
use crate::dto::{LoginRequest, LoginResponse, UserInfo};
use crate::services::AuthService;
use axum::{extract::State, Extension, Json};
use sqlx::PgPool;
use std::sync::Arc;

/// POST /api/auth/login
pub async fn login(
    State(pool): State<PgPool>,
    State(auth_service): State<Arc<AuthService>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    // Find user by username
    let user = UserRepository::find_by_username(&pool, &payload.username)
        .await?
        .ok_or_else(|| ApiError::AuthenticationError("Invalid credentials".to_string()))?;

    // Authenticate and generate token
    let response = auth_service.authenticate(&user, &payload.password)?;

    Ok(Json(response))
}

/// GET /api/auth/me
pub async fn me(
    State(pool): State<PgPool>,
    Extension(claims): Extension<crate::dto::Claims>,
) -> Result<Json<UserInfo>, ApiError> {
    let user = UserRepository::find_by_id(&pool, claims.sub)
        .await?
        .ok_or_else(|| ApiError::AuthenticationError("Invalid credentials".to_string()))?;

    Ok(Json(UserInfo {
        id: user.id,
        username: user.username.clone(),
        permissions: user.get_permissions(),
    }))
}

/// POST /api/auth/logout
pub async fn logout() -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(serde_json::json!({
        "message": "Logout successful"
    })))
}
