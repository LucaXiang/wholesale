use crate::api::error::ApiError;
use crate::db::repositories::{CategoryCreateArgs, CategoryRepository, CategoryUpdateArgs};
use crate::dto::categories::{CategoryResponse, CreateCategoryRequest, UpdateCategoryRequest};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;

/// POST /api/categories - Create new category
pub async fn create_category(
    State(pool): State<PgPool>,
    Json(req): Json<CreateCategoryRequest>,
) -> Result<(StatusCode, Json<CategoryResponse>), ApiError> {
    // Validation
    if req.name.trim().is_empty() {
        return Err(ApiError::ValidationError(
            "Name cannot be empty".to_string(),
        ));
    }
    if req.name.len() > 100 {
        return Err(ApiError::ValidationError("Name too long".to_string()));
    }

    let args = CategoryCreateArgs {
        name: &req.name,
        description: req.description.as_deref(),
    };

    let category = CategoryRepository::create(&pool, args).await?;

    Ok((StatusCode::CREATED, Json(category.into())))
}

/// GET /api/categories - List all active categories
pub async fn list_categories(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<CategoryResponse>>, ApiError> {
    let categories = CategoryRepository::find_all(&pool).await?;
    let response = categories.into_iter().map(Into::into).collect();
    Ok(Json(response))
}

/// GET /api/categories/:id - Get category by ID
pub async fn get_category(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<CategoryResponse>, ApiError> {
    let category = CategoryRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Category {} not found", id)))?;

    Ok(Json(category.into()))
}

/// PUT /api/categories/:id - Update category
pub async fn update_category(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateCategoryRequest>,
) -> Result<Json<CategoryResponse>, ApiError> {
    // Validation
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

    let args = CategoryUpdateArgs {
        name: req.name.as_deref(),
        description: req.description.as_deref(),
        is_active: req.is_active,
    };

    let category = CategoryRepository::update(&pool, id, args)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                ApiError::NotFound(format!("Category {} not found", id))
            }
            _ => ApiError::from(e),
        })?;

    Ok(Json(category.into()))
}

/// DELETE /api/categories/:id - Delete category (soft delete)
pub async fn delete_category(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    CategoryRepository::delete(&pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
