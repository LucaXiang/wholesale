use crate::api::error::ApiError;
use crate::db::repositories::{UserRepository, traits::SearchableRepository};
use crate::dto::{CreateUserRequest, DeleteUsersRequest, UpdateUserRequest, UserResponse};
use crate::services::AuthService;
use axum::{
    Router,
    extract::{Path, Query, State},
    response::Json,
    routing::get,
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
    let (page, page_size) = super::pagination(params.page, params.page_size, 10)?;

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
        (total + page_size - 1) / page_size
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

async fn hash_password(auth: Arc<AuthService>, password: String) -> Result<String, ApiError> {
    if !(12..=72).contains(&password.len()) {
        return Err(ApiError::ValidationError(
            "密码长度应为 12 至 72 字节".into(),
        ));
    }
    tokio::task::spawn_blocking(move || auth.hash_password(&password))
        .await
        .map_err(|e| ApiError::InternalError(e.to_string()))?
        .map_err(|e| ApiError::InternalError(e.to_string()))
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

    if payload.username.trim().is_empty() || payload.username.trim() != payload.username {
        return Err(ApiError::ValidationError(
            "用户名不能为空或包含首尾空格".into(),
        ));
    }
    let password_hash = hash_password(auth_service, payload.password).await?;
    let permissions = serde_json::to_value(payload.permissions.unwrap_or_default())
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    let user =
        UserRepository::create(&pool, &payload.username, &password_hash, &permissions).await?;

    Ok(Json(UserResponse::from(user)))
}

/// PUT /api/users/:id
pub async fn update(
    State(pool): State<PgPool>,
    State(auth_service): State<Arc<AuthService>>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, ApiError> {
    let user = UserRepository::find_by_id(&pool, id)
        .await?
        .ok_or_else(|| ApiError::NotFound("用户不存在".into()))?;
    if user.username == "admin"
        && payload
            .permissions
            .as_ref()
            .is_some_and(|grants| !grants.iter().any(|grant| grant == "*"))
    {
        return Err(ApiError::Forbidden("不能移除初始管理员的管理权限".into()));
    }
    if payload.password.is_none() && payload.permissions.is_none() {
        return Err(ApiError::BadRequest("请选择要修改的密码或权限".into()));
    }
    let hash = match payload.password {
        Some(password) => Some(hash_password(auth_service, password).await?),
        None => None,
    };
    let permissions = payload.permissions.map(serde_json::Value::from);
    let user = UserRepository::update(&pool, id, hash, permissions).await?;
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
    let mut tx = pool.begin().await?;
    let rows = sqlx::query_scalar::<_, String>(
        "SELECT username FROM users WHERE id=ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(&payload.ids)
    .fetch_all(&mut *tx)
    .await?;
    if rows.iter().any(|name| name == "admin") {
        return Err(ApiError::Forbidden("不能删除初始管理员".into()));
    }
    if rows.len() != payload.ids.len() {
        return Err(ApiError::BadRequest("用户不存在或重复选择".into()));
    }
    let deleted_count = sqlx::query("DELETE FROM users WHERE id=ANY($1)")
        .bind(&payload.ids)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    tx.commit().await?;
    Ok(Json(
        serde_json::json!({ "message": "Users deleted successfully", "count": deleted_count }),
    ))
}

pub fn router() -> Router<crate::api::AppState> {
    Router::new()
        .route("/", get(list).post(create).delete(delete_bulk))
        .route("/{id}", get(get_user).put(update).delete(delete_user))
}
