use crate::api::error::ApiError;
use crate::db::repositories::UserRepository;
use crate::dto::{LoginRequest, LoginResponse, UserInfo};
use crate::services::AuthService;
use axum::{Extension, Json, extract::State};
use sqlx::PgPool;
use std::sync::Arc;

/// POST /api/auth/login
pub async fn login(
    State(pool): State<PgPool>,
    State(auth_service): State<Arc<AuthService>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    if payload.password.len() > 72 {
        return Err(ApiError::Unauthorized);
    }
    // Find user by username
    let user = UserRepository::find_by_username(&pool, &payload.username)
        .await?
        .ok_or_else(|| ApiError::AuthenticationError("Invalid credentials".to_string()))?;

    let jti = uuid::Uuid::new_v4();
    let user_id = user.id;
    let version = user.updated_at;
    let response = tokio::task::spawn_blocking(move || {
        auth_service.authenticate(&user, &payload.password, jti)
    })
    .await
    .map_err(|e| ApiError::InternalError(e.to_string()))??;

    // A concurrent password/permission change must not leave a stale session.
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT id FROM users WHERE id=$1 AND updated_at=$2 AND is_active FOR SHARE")
        .bind(user_id)
        .bind(version)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::Unauthorized)?;
    sqlx::query("DELETE FROM sessions WHERE expires_at <= now()")
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO sessions(id, user_id, expires_at) VALUES ($1,$2,to_timestamp($3))")
        .bind(jti)
        .bind(user_id)
        .bind(response.expires_at as f64)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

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
pub async fn logout(
    State(pool): State<PgPool>,
    Extension(claims): Extension<crate::dto::Claims>,
) -> Result<Json<serde_json::Value>, ApiError> {
    sqlx::query("DELETE FROM sessions WHERE id=$1")
        .bind(claims.jti)
        .execute(&pool)
        .await?;
    Ok(Json(serde_json::json!({
        "message": "Logout successful"
    })))
}
