use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::ProductUnitTagRepository;
use crate::dto::auth::Claims;
use crate::dto::tags::{SetProductUnitTagsRequest, TagResponse};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sqlx::PgPool;

/// GET /api/product-units/:id/tags - Get all tags for a product unit
pub async fn get_product_unit_tags(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(product_unit_id): Path<i64>,
) -> Result<Json<Vec<TagResponse>>, ApiError> {
    check_permission(&claims, "products:read")?;

    let tags =
        ProductUnitTagRepository::find_tags_by_product_unit(&pool, product_unit_id).await?;
    let responses: Vec<TagResponse> = tags.into_iter().map(|t| t.into()).collect();

    Ok(Json(responses))
}

/// PUT /api/product-units/:id/tags - Set tags for a product unit (replaces all)
pub async fn set_product_unit_tags(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(product_unit_id): Path<i64>,
    Json(req): Json<SetProductUnitTagsRequest>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "products:update")?;

    ProductUnitTagRepository::set_tags(&pool, product_unit_id, &req.tag_ids).await?;

    Ok(StatusCode::NO_CONTENT)
}

/// POST /api/product-units/:id/tags/:tag_id - Add single tag to product unit
pub async fn add_product_unit_tag(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path((product_unit_id, tag_id)): Path<(i64, i64)>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "products:update")?;

    ProductUnitTagRepository::add_tag(&pool, product_unit_id, tag_id).await?;

    Ok(StatusCode::CREATED)
}

/// DELETE /api/product-units/:id/tags/:tag_id - Remove tag from product unit
pub async fn remove_product_unit_tag(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path((product_unit_id, tag_id)): Path<(i64, i64)>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "products:update")?;

    ProductUnitTagRepository::remove_tag(&pool, product_unit_id, tag_id).await?;

    Ok(StatusCode::NO_CONTENT)
}
