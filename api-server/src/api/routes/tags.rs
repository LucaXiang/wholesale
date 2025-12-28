use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::{TagCreateArgs, TagRepository, TagUpdateArgs};
use crate::dto::auth::Claims;
use crate::dto::tags::{
    BulkCreateTagRequest, CreateTagRequest, DeleteTagsRequest, TagResponse, TagWithUsageResponse,
    UpdateTagRequest,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sqlx::PgPool;

/// GET /api/tags - List all tags
pub async fn list_tags(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<TagResponse>>, ApiError> {
    check_permission(&claims, "tags:read")?;

    let tags = TagRepository::find_all(&pool).await?;
    let responses: Vec<TagResponse> = tags.into_iter().map(|t| t.into()).collect();

    Ok(Json(responses))
}

/// GET /api/tags/with-usage - List all tags with usage count
pub async fn list_tags_with_usage(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<TagWithUsageResponse>>, ApiError> {
    check_permission(&claims, "tags:read")?;

    let tags = TagRepository::find_all_with_usage(&pool).await?;
    let responses: Vec<TagWithUsageResponse> = tags.into_iter().map(|t| t.into()).collect();

    Ok(Json(responses))
}

/// GET /api/tags/:id - Get tag by ID
pub async fn get_tag(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<TagResponse>, ApiError> {
    check_permission(&claims, "tags:read")?;

    let tag = TagRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Tag not found".to_string()))?;

    Ok(Json(tag.into()))
}

/// POST /api/tags - Create new tag
pub async fn create_tag(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CreateTagRequest>,
) -> Result<(StatusCode, Json<TagResponse>), ApiError> {
    check_permission(&claims, "tags:create")?;

    // Validation
    if req.name.trim().is_empty() {
        return Err(ApiError::ValidationError(
            "Tag name cannot be empty".to_string(),
        ));
    }
    if req.name.len() > 50 {
        return Err(ApiError::ValidationError("Tag name too long".to_string()));
    }

    // Validate color format
    if !req.color.starts_with('#') || req.color.len() != 7 {
        return Err(ApiError::ValidationError(
            "Color must be in hex format (#RRGGBB)".to_string(),
        ));
    }

    // Check for duplicate name
    if let Ok(Some(_)) = TagRepository::find_by_name(&pool, &req.name).await {
        return Err(ApiError::Conflict(
            "A tag with this name already exists".to_string(),
        ));
    }

    let args = TagCreateArgs {
        name: &req.name,
        color: &req.color,
    };

    let tag = TagRepository::create(&pool, args).await?;

    Ok((StatusCode::CREATED, Json(tag.into())))
}

/// PUT /api/tags/:id - Update tag
pub async fn update_tag(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateTagRequest>,
) -> Result<Json<TagResponse>, ApiError> {
    check_permission(&claims, "tags:update")?;

    // Check if tag exists
    let existing_tag = TagRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Tag not found".to_string()))?;

    // Prevent updating system tags
    if existing_tag.is_system {
        return Err(ApiError::Forbidden(
            "Cannot update system tag".to_string(),
        ));
    }

    // Validation
    if let Some(ref name) = req.name {
        if name.trim().is_empty() {
            return Err(ApiError::ValidationError(
                "Tag name cannot be empty".to_string(),
            ));
        }
        if name.len() > 50 {
            return Err(ApiError::ValidationError("Tag name too long".to_string()));
        }

        // Check for duplicate name (excluding current tag)
        if let Ok(Some(existing)) = TagRepository::find_by_name(&pool, name).await {
            if existing.id != id {
                return Err(ApiError::Conflict(
                    "A tag with this name already exists".to_string(),
                ));
            }
        }
    }

    if let Some(ref color) = req.color {
        if !color.starts_with('#') || color.len() != 7 {
            return Err(ApiError::ValidationError(
                "Color must be in hex format (#RRGGBB)".to_string(),
            ));
        }
    }

    let args = TagUpdateArgs {
        name: req.name.as_deref(),
        color: req.color.as_deref(),
        is_active: req.is_active,
    };

    let tag = TagRepository::update(&pool, id, args).await?;

    Ok(Json(tag.into()))
}

/// DELETE /api/tags/:id - Delete tag (soft delete)
pub async fn delete_tag(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "tags:delete")?;

    // Check if tag exists
    let existing_tag = TagRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Tag not found".to_string()))?;

    // Prevent deleting system tags
    if existing_tag.is_system {
        return Err(ApiError::Forbidden(
            "Cannot delete system tag".to_string(),
        ));
    }

    TagRepository::delete(&pool, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

/// DELETE /api/tags - Bulk delete tags (hard delete)
pub async fn bulk_delete_tags(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<DeleteTagsRequest>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "tags:delete")?;

    // Check for system tags before deleting
    for id in &payload.ids {
        if let Ok(Some(tag)) = TagRepository::find_by_id(&pool, *id).await {
            if tag.is_system {
                return Err(ApiError::Forbidden(format!(
                    "Cannot delete system tag: {}",
                    tag.name
                )));
            }
        }
    }

    TagRepository::delete_bulk(&pool, &payload.ids).await?;
    Ok(Json(()))
}

/// POST /api/tags/bulk - Bulk create tags
pub async fn bulk_create_tags(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<BulkCreateTagRequest>,
) -> Result<Json<Vec<TagResponse>>, ApiError> {
    check_permission(&claims, "tags:create")?;

    if payload.items.is_empty() {
        return Ok(Json(Vec::new()));
    }

    // Validate all items first
    for item in &payload.items {
        if item.name.trim().is_empty() {
            return Err(ApiError::ValidationError(
                "Tag name cannot be empty".to_string(),
            ));
        }
        if item.name.len() > 50 {
            return Err(ApiError::ValidationError("Tag name too long".to_string()));
        }

        // Validate color format
        if !item.color.starts_with('#') || item.color.len() != 7 {
            return Err(ApiError::ValidationError(
                "Color must be in hex format (#RRGGBB)".to_string(),
            ));
        }

        // Check for duplicate name
        if let Ok(Some(_)) = TagRepository::find_by_name(&pool, &item.name).await {
            return Err(ApiError::Conflict(format!(
                "A tag with name '{}' already exists",
                item.name
            )));
        }
    }

    let args: Vec<TagCreateArgs<'_>> = payload
        .items
        .iter()
        .map(|item| TagCreateArgs {
            name: &item.name,
            color: &item.color,
        })
        .collect();

    let tags = TagRepository::create_bulk(&pool, args).await?;

    let responses: Vec<TagResponse> = tags.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}
