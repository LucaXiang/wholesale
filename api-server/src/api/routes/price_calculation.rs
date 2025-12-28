use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::dto::pricing::{
    BatchCalculatePriceRequest, BatchPriceCalculationResponse, CalculatePriceRequest,
    DetailedPriceCalculationResponse, PriceCalculationResponse,
};
use crate::dto::Claims;
use crate::services::pricing::PricingEngine;
use axum::{extract::State, Extension, Json};
use sqlx::PgPool;

/// POST /api/pricing/calculate - Calculate price (fast version for shopping cart)
///
/// Returns only the final price and applied rule.
/// Optimized for performance (<5ms typical response time).
///
/// Use this for:
/// - Shopping cart price calculation
/// - Order creation
/// - Bulk pricing operations
pub async fn calculate_price(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CalculatePriceRequest>,
) -> Result<Json<PriceCalculationResponse>, ApiError> {
    check_permission(&claims, "pricing:calculate")?;

    // Validation
    if req.quantity <= 0 {
        return Err(ApiError::ValidationError(
            "Quantity must be greater than 0".to_string(),
        ));
    }

    let result = PricingEngine::calculate_price(
        &pool,
        req.product_unit_id,
        req.quantity,
        req.customer_id,
    )
    .await
    .map_err(|e| ApiError::InternalError(e.to_string()))?;

    Ok(Json(result.into()))
}

/// POST /api/pricing/calculate-detailed - Calculate price with full details (for debugging/management)
///
/// Returns ALL matching rules, calculation steps, and detailed audit trail.
/// Use this when you need transparency for:
/// - Customer service (explain pricing)
/// - Price rule management (verify configuration)
/// - Debugging price calculations
///
/// Performance: 10-20ms (slower than standard version)
pub async fn calculate_price_detailed(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CalculatePriceRequest>,
) -> Result<Json<DetailedPriceCalculationResponse>, ApiError> {
    check_permission(&claims, "pricing:calculate")?;

    // Validation
    if req.quantity <= 0 {
        return Err(ApiError::ValidationError(
            "Quantity must be greater than 0".to_string(),
        ));
    }

    let result = PricingEngine::calculate_price_detailed(
        &pool,
        req.product_unit_id,
        req.quantity,
        req.customer_id,
    )
    .await
    .map_err(|e| ApiError::InternalError(e.to_string()))?;

    Ok(Json(result.into()))
}

/// POST /api/pricing/calculate-batch - Batch calculate prices for shopping cart
///
/// Calculates prices for multiple items in a single request.
/// Uses the fast calculation method for optimal performance.
pub async fn calculate_batch_prices(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<BatchCalculatePriceRequest>,
) -> Result<Json<BatchPriceCalculationResponse>, ApiError> {
    check_permission(&claims, "pricing:calculate")?;

    // Validation
    if req.items.is_empty() {
        return Err(ApiError::ValidationError(
            "At least one item is required".to_string(),
        ));
    }

    for item in &req.items {
        if item.quantity <= 0 {
            return Err(ApiError::ValidationError(
                "Quantity must be greater than 0".to_string(),
            ));
        }
    }

    let items: Vec<(i64, i32)> = req
        .items
        .into_iter()
        .map(|item| (item.product_unit_id, item.quantity))
        .collect();

    let results = PricingEngine::calculate_cart_prices(&pool, items, req.customer_id)
        .await
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    let response = BatchPriceCalculationResponse {
        items: results.into_iter().map(Into::into).collect(),
    };

    Ok(Json(response))
}
