use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::dto::Claims;
use crate::dto::pricing::{
    BatchCalculatePriceRequest, BatchPriceCalculationResponse, CalculatePriceRequest,
    DetailedPriceCalculationResponse, PriceCalculationResponse,
};
use crate::services::pricing::{PricingEngine, PricingError};
impl From<PricingError> for ApiError {
    fn from(error: PricingError) -> Self {
        match error {
            PricingError::DatabaseError(db) => Self::DatabaseError(db),
            PricingError::InvalidQuantity(_) => Self::ValidationError("数量必须为正整数".into()),
            PricingError::CustomerNotFound(_) => Self::NotFound("客户不存在或已停用".into()),
            _ => Self::NotFound("找不到可销售的商品或规格".into()),
        }
    }
}
use axum::{Extension, Json, extract::State};
use sqlx::PgPool;

fn check_pricing_access(claims: &Claims, customer_id: Option<i64>) -> Result<(), ApiError> {
    check_permission(claims, "pricing:calculate")?;
    check_permission(claims, "products:read")?;
    if customer_id.is_some() {
        check_permission(claims, "customers:read")?;
    }
    Ok(())
}

/// POST /api/pricing/calculate - Calculate price (fast version for shopping cart)
///
/// Returns only the final price and applied rule.
/// Uses the same batched lookup as order drafts.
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
    check_pricing_access(&claims, req.customer_id)?;

    // Validation
    if req.quantity <= 0 {
        return Err(ApiError::ValidationError("数量必须为正整数".to_string()));
    }

    let result =
        PricingEngine::calculate_price(&pool, req.product_unit_id, req.quantity, req.customer_id)
            .await?;

    Ok(Json(result.into()))
}

/// POST /api/pricing/calculate-detailed - Calculate price with full details (for debugging/management)
///
/// Returns ALL matching rules, calculation steps, and detailed audit trail.
/// Use this when you need transparency for:
/// - Customer service (explain pricing)
/// - Price rule management (verify configuration)
/// - Debugging price calculations
pub async fn calculate_price_detailed(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CalculatePriceRequest>,
) -> Result<Json<DetailedPriceCalculationResponse>, ApiError> {
    check_pricing_access(&claims, req.customer_id)?;

    // Validation
    if req.quantity <= 0 {
        return Err(ApiError::ValidationError("数量必须为正整数".to_string()));
    }

    let result = PricingEngine::calculate_price_detailed(
        &pool,
        req.product_unit_id,
        req.quantity,
        req.customer_id,
    )
    .await?;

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
    check_pricing_access(&claims, req.customer_id)?;

    // Validation
    if !(1..=500).contains(&req.items.len()) {
        return Err(ApiError::ValidationError(
            "每次核价需要 1 至 500 项商品".to_string(),
        ));
    }

    for item in &req.items {
        if item.quantity <= 0 {
            return Err(ApiError::ValidationError("数量必须为正整数".to_string()));
        }
    }

    let items: Vec<(i64, i32)> = req
        .items
        .into_iter()
        .map(|item| (item.product_unit_id, item.quantity))
        .collect();

    let results = PricingEngine::calculate_cart_prices(&pool, items, req.customer_id).await?;

    let response = BatchPriceCalculationResponse {
        items: results.into_iter().map(Into::into).collect(),
    };

    Ok(Json(response))
}
