use crate::api::error::ApiError;
use crate::db::repositories::{traits::SearchableRepository, UserRepository};
use crate::dto::{CreateUserRequest, DeleteUsersRequest, UpdateUserRequest, UserResponse};
use crate::services::AuthService;
use axum::{
    extract::{Path, Query, State},
    response::Json,
    routing::get,
    Router,
};
use serde::Deserialize;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct UserListRequest {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub search: Option<String>,
    pub search_key: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<i32>,
}

#[derive(serde::Serialize)]
pub struct PaginatedUserResponse {
    pub items: Vec<UserResponse>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

/// GET /api/users
pub async fn list(
    State(pool): State<PgPool>,
    Query(params): Query<UserListRequest>,
) -> Result<Json<PaginatedUserResponse>, ApiError> {
    let page = params.page.unwrap_or(1);
    let page_size = params.page_size.unwrap_or(10);

    // Validate page size
    if page < 1 {
        return Err(ApiError::BadRequest(
            "Page must be greater than 0".to_string(),
        ));
    }

    let (items, total) = UserRepository::find_with_filter(
        &pool,
        page,
        page_size,
        params.search,
        params.search_key,
        params.sort_by,
        params.sort_order,
    )
    .await?;

    let total_pages = if page_size > 0 {
        (total as f64 / page_size as f64).ceil() as i64
    } else {
        1
    };

    let user_responses: Vec<UserResponse> = items.into_iter().map(UserResponse::from).collect();

    Ok(Json(PaginatedUserResponse {
        items: user_responses,
        total,
        page,
        page_size,
        total_pages,
    }))
}

/// GET /api/users/:id
pub async fn get_user(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<UserResponse>, ApiError> {
    let user = UserRepository::find_by_id(&pool, id)
        .await?
        .ok_or_else(|| ApiError::NotFound("User not found".to_string()))?;

    Ok(Json(UserResponse::from(user)))
}

/// POST /api/users
pub async fn create(
    State(pool): State<PgPool>,
    State(auth_service): State<Arc<AuthService>>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<Json<UserResponse>, ApiError> {
    // Check if username exists
    if UserRepository::find_by_username(&pool, &payload.username)
        .await?
        .is_some()
    {
        return Err(ApiError::Conflict("Username already exists".to_string()));
    }

    // Hash password
    let password_hash = auth_service
        .hash_password(&payload.password)
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    let permissions = serde_json::to_value(payload.permissions.unwrap_or_default())
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    let user = UserRepository::create(
        &pool,
        &payload.username,
        &password_hash,
        &permissions,
        payload.customer_group_id,
    )
    .await?;

    Ok(Json(UserResponse::from(user)))
}

/// PUT /api/users/:id
pub async fn update(
    State(pool): State<PgPool>,
    State(auth_service): State<Arc<AuthService>>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, ApiError> {
    let mut user = UserRepository::find_by_id(&pool, id)
        .await?
        .ok_or_else(|| ApiError::NotFound("User not found".to_string()))?;

    // Update password if provided
    if let Some(password) = payload.password {
        let password_hash = auth_service
            .hash_password(&password)
            .map_err(|e| ApiError::InternalError(e.to_string()))?;

        user = UserRepository::update_password(&pool, id, &password_hash).await?;
    }

    // Update permissions if provided
    if let Some(permissions) = payload.permissions {
        let perms_json = serde_json::to_value(permissions)
            .map_err(|e| ApiError::InternalError(e.to_string()))?;

        user = UserRepository::update_permissions(&pool, id, &perms_json).await?;
    }

    // Update customer group if provided (including explicit null to remove group)
    if payload.customer_group_id.is_some() {
        user = UserRepository::update_customer_group(&pool, id, payload.customer_group_id).await?;
    }

    Ok(Json(UserResponse::from(user)))
}

/// DELETE /api/users/:id
pub async fn delete_user(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<serde_json::Value>, ApiError> {
    // Check if user is admin
    let user = UserRepository::find_by_id(&pool, id)
        .await?
        .ok_or_else(|| ApiError::NotFound("User not found".to_string()))?;

    if user.username == "admin" {
        return Err(ApiError::Forbidden(
            "Cannot delete root admin user".to_string(),
        ));
    }

    UserRepository::delete(&pool, id)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => ApiError::NotFound("User not found".to_string()),
            _ => ApiError::DatabaseError(e),
        })?;

    Ok(Json(
        serde_json::json!({ "message": "User deleted successfully" }),
    ))
}

/// DELETE /api/users
pub async fn delete_bulk(
    State(pool): State<PgPool>,
    Json(payload): Json<DeleteUsersRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut deleted_count = 0;

    for id in payload.ids {
        // Check if user is admin
        if let Ok(Some(user)) = UserRepository::find_by_id(&pool, id).await {
            if user.username == "admin" {
                return Err(ApiError::Forbidden(
                    "Cannot delete root admin user".to_string(),
                ));
            }

            if UserRepository::delete(&pool, id).await.is_ok() {
                deleted_count += 1;
            }
        }
    }

    Ok(Json(
        serde_json::json!({ "message": "Users deleted successfully", "count": deleted_count }),
    ))
}

pub fn router() -> Router<crate::api::AppState> {
    Router::new()
        .route("/", get(list).post(create).delete(delete_bulk))
        .route("/{id}", get(get_user).put(update).delete(delete_user))
}
