use crate::api::error::ApiError;
use crate::db::repositories::categories;
use crate::dto::categories::{CategoryResponse, CreateCategoryRequest, UpdateCategoryRequest};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;

pub async fn create_category(
    State(pool): State<PgPool>,
    Json(req): Json<CreateCategoryRequest>,
) -> Result<(StatusCode, Json<CategoryResponse>), ApiError> {
    if req.name.trim().is_empty() {
        return Err(ApiError::ValidationError(
            "Name cannot be empty".to_string(),
        ));
    }
    if req.name.len() > 100 {
        return Err(ApiError::ValidationError("Name too long".to_string()));
    }

    let category = categories::create(
        &pool,
        categories::CategoryCreateArgs {
            name: &req.name,
            description: req.description.as_deref(),
            is_active: req.is_active,
        },
    )
    .await?;

    Ok((StatusCode::CREATED, Json(category.into())))
}

pub async fn list_categories(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<CategoryResponse>>, ApiError> {
    let categories = categories::get_all(&pool).await?;
    let response = categories.into_iter().map(Into::into).collect();
    Ok(Json(response))
}

pub async fn get_category(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<CategoryResponse>, ApiError> {
    let category = categories::get_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Category not found".to_string()))?;

    Ok(Json(category.into()))
}

pub async fn update_category(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateCategoryRequest>,
) -> Result<Json<CategoryResponse>, ApiError> {
    if let Some(name) = &req.name {
        if name.trim().is_empty() {
            return Err(ApiError::ValidationError(
                "Name cannot be empty".to_string(),
            ));
        }
        if name.len() > 100 {
            return Err(ApiError::ValidationError("Name too long".to_string()));
        }
    }

    let category = categories::update(
        &pool,
        id,
        categories::CategoryUpdateArgs {
            name: req.name.as_deref(),
            description: req.description.as_deref(),
            is_active: req.is_active,
        },
    )
    .await?
    .ok_or(ApiError::NotFound("Category not found".to_string()))?;

    Ok(Json(category.into()))
}

pub async fn delete_category(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let deleted = categories::delete(&pool, id).await?;

    if !deleted {
        return Err(ApiError::NotFound("Category not found".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}
