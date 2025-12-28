use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::{TierPriceCreateArgs, TierPriceRepository, TierPriceUpdateArgs};
use crate::dto::pricing::{
    BatchCreateTierPricesRequest, CreateTierPriceRequest, DeleteTierPricesRequest,
    TierPriceResponse, UpdateTierPriceRequest,
};
use crate::dto::Claims;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Extension, Json,
};
use serde::Deserialize;
use sqlx::PgPool;

#[derive(Debug, Deserialize)]
pub struct TierPriceQuery {
    pub product_unit_id: Option<i64>,
}

/// POST /api/tier-prices - Create new tier price
pub async fn create_tier_price(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CreateTierPriceRequest>,
) -> Result<(StatusCode, Json<TierPriceResponse>), ApiError> {
    check_permission(&claims, "tier_prices:create")?;

    // Validation
    if req.min_quantity <= 0 {
        return Err(ApiError::ValidationError(
            "Minimum quantity must be greater than 0".to_string(),
        ));
    }
    if req.price < rust_decimal::Decimal::ZERO {
        return Err(ApiError::ValidationError(
            "Price cannot be negative".to_string(),
        ));
    }

    let args = TierPriceCreateArgs {
        product_unit_id: req.product_unit_id,
        min_quantity: req.min_quantity,
        price: req.price,
    };

    let tier = TierPriceRepository::create(&pool, args).await?;

    Ok((StatusCode::CREATED, Json(tier.into())))
}

/// POST /api/tier-prices/batch - Batch create tier prices for a product unit
pub async fn batch_create_tier_prices(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<BatchCreateTierPricesRequest>,
) -> Result<(StatusCode, Json<Vec<TierPriceResponse>>), ApiError> {
    check_permission(&claims, "tier_prices:create")?;

    // Validation
    if req.tiers.is_empty() {
        return Err(ApiError::ValidationError(
            "At least one tier is required".to_string(),
        ));
    }

    for tier in &req.tiers {
        if tier.min_quantity <= 0 {
            return Err(ApiError::ValidationError(
                "Minimum quantity must be greater than 0".to_string(),
            ));
        }
        if tier.price < rust_decimal::Decimal::ZERO {
            return Err(ApiError::ValidationError(
                "Price cannot be negative".to_string(),
            ));
        }
    }

    let tier_args: Vec<(i32, rust_decimal::Decimal)> = req
        .tiers
        .into_iter()
        .map(|t| (t.min_quantity, t.price))
        .collect();

    let tiers = TierPriceRepository::create_batch(&pool, req.product_unit_id, tier_args).await?;

    let response = tiers.into_iter().map(Into::into).collect();
    Ok((StatusCode::CREATED, Json(response)))
}

/// GET /api/tier-prices - List tier prices (optionally filtered by product_unit_id)
pub async fn list_tier_prices(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(query): Query<TierPriceQuery>,
) -> Result<Json<Vec<TierPriceResponse>>, ApiError> {
    check_permission(&claims, "tier_prices:read")?;

    let tiers = if let Some(product_unit_id) = query.product_unit_id {
        TierPriceRepository::find_by_product_unit(&pool, product_unit_id).await?
    } else {
        TierPriceRepository::find_all(&pool).await?
    };

    let response = tiers.into_iter().map(Into::into).collect();
    Ok(Json(response))
}

/// GET /api/tier-prices/:id - Get tier price by ID
pub async fn get_tier_price(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<TierPriceResponse>, ApiError> {
    check_permission(&claims, "tier_prices:read")?;

    let tier = TierPriceRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Tier price {} not found", id)))?;

    Ok(Json(tier.into()))
}

/// PUT /api/tier-prices/:id - Update tier price
pub async fn update_tier_price(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateTierPriceRequest>,
) -> Result<Json<TierPriceResponse>, ApiError> {
    check_permission(&claims, "tier_prices:update")?;

    // Validation
    if let Some(min_quantity) = req.min_quantity {
        if min_quantity <= 0 {
            return Err(ApiError::ValidationError(
                "Minimum quantity must be greater than 0".to_string(),
            ));
        }
    }
    if let Some(price) = req.price {
        if price < rust_decimal::Decimal::ZERO {
            return Err(ApiError::ValidationError(
                "Price cannot be negative".to_string(),
            ));
        }
    }

    let args = TierPriceUpdateArgs {
        min_quantity: req.min_quantity,
        price: req.price,
        is_active: req.is_active,
    };

    let tier = TierPriceRepository::update(&pool, id, args)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => ApiError::NotFound(format!("Tier price {} not found", id)),
            _ => ApiError::from(e),
        })?;

    Ok(Json(tier.into()))
}

/// DELETE /api/tier-prices/:id - Delete tier price (soft delete)
pub async fn delete_tier_price(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "tier_prices:delete")?;

    TierPriceRepository::delete(&pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// DELETE /api/tier-prices - Bulk delete tier prices (hard delete)
pub async fn bulk_delete_tier_prices(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<DeleteTierPricesRequest>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "tier_prices:delete")?;

    TierPriceRepository::delete_bulk(&pool, &payload.ids).await?;
    Ok(Json(()))
}
