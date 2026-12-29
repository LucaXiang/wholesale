use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::{
    ProductUnitCreateArgs, ProductUnitRepository, ProductUnitUpdateArgs, TierPriceRepository,
};
use crate::dto::auth::Claims;
use crate::dto::product_units::{
    CreateProductUnitRequest, ProductUnitResponse, UpdateProductUnitRequest,
};
use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;

/// Get all product units for a specific product
pub async fn list_product_units(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(product_id): Path<i64>,
) -> Result<Json<Vec<ProductUnitResponse>>, ApiError> {
    check_permission(&claims, "products:read")?;

    let units = ProductUnitRepository::find_by_product_id(&pool, product_id).await?;
    let unit_ids: Vec<i64> = units.iter().map(|u| u.id).collect();

    let tier_prices = TierPriceRepository::find_by_product_unit_ids(&pool, &unit_ids).await?;

    let responses: Vec<ProductUnitResponse> = units
        .into_iter()
        .map(|u| {
            let mut response: ProductUnitResponse = u.clone().into();
            let tiers = tier_prices
                .iter()
                .filter(|t| t.product_unit_id == u.id)
                .cloned()
                .map(|t| t.into())
                .collect::<Vec<_>>();
            if !tiers.is_empty() {
                response.tier_prices = Some(tiers);
            }
            response
        })
        .collect();

    Ok(Json(responses))
}

/// Get a single product unit by ID
pub async fn get_product_unit(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<ProductUnitResponse>, ApiError> {
    check_permission(&claims, "products:read")?;

    let unit = ProductUnitRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Product unit not found".to_string()))?;

    let tier_prices = TierPriceRepository::find_by_product_unit(&pool, id).await?;

    let mut response: ProductUnitResponse = unit.into();
    if !tier_prices.is_empty() {
        response.tier_prices = Some(tier_prices.into_iter().map(|t| t.into()).collect());
    }

    Ok(Json(response))
}

/// Get product unit by barcode
pub async fn get_product_unit_by_barcode(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(barcode): Path<String>,
) -> Result<Json<ProductUnitResponse>, ApiError> {
    check_permission(&claims, "products:read")?;

    let unit = ProductUnitRepository::find_by_barcode(&pool, &barcode)
        .await?
        .ok_or(ApiError::NotFound(
            "Product unit with this barcode not found".to_string(),
        ))?;

    let tier_prices = TierPriceRepository::find_by_product_unit(&pool, unit.id).await?;

    let mut response: ProductUnitResponse = unit.into();
    if !tier_prices.is_empty() {
        response.tier_prices = Some(tier_prices.into_iter().map(|t| t.into()).collect());
    }

    Ok(Json(response))
}

/// Get default product unit for a product
pub async fn get_default_product_unit(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(product_id): Path<i64>,
) -> Result<Json<ProductUnitResponse>, ApiError> {
    check_permission(&claims, "products:read")?;

    let unit = ProductUnitRepository::find_default_by_product_id(&pool, product_id)
        .await?
        .ok_or(ApiError::NotFound(
            "Default product unit not found".to_string(),
        ))?;

    let tier_prices = TierPriceRepository::find_by_product_unit(&pool, unit.id).await?;

    let mut response: ProductUnitResponse = unit.into();
    if !tier_prices.is_empty() {
        response.tier_prices = Some(tier_prices.into_iter().map(|t| t.into()).collect());
    }

    Ok(Json(response))
}

/// Create a new product unit
pub async fn create_product_unit(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CreateProductUnitRequest>,
) -> Result<(StatusCode, Json<ProductUnitResponse>), ApiError> {
    check_permission(&claims, "products:create")?;

    let mut tx = pool.begin().await?;
    let response = create_unit(&mut tx, req).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(response)))
}

async fn create_unit(
    conn: &mut sqlx::PgConnection,
    req: CreateProductUnitRequest,
) -> Result<ProductUnitResponse, ApiError> {
    if req.is_default == Some(true) || req.unit_name.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "包装单位必须有名称，基础单位随商品自动创建".into(),
        ));
    }
    let args = ProductUnitCreateArgs {
        product_id: req.product_id,
        unit_name: &req.unit_name,
        barcode: req.barcode.as_deref().filter(|b| !b.trim().is_empty()),
        conversion_factor: req.conversion_factor,
        level: req.level,
        description: req.description.as_deref(),
        price_multiplier: req.price_multiplier,
        is_purchasable: req.is_purchasable,
        is_salable: req.is_salable,
        is_default: req.is_default,
    };

    let unit = ProductUnitRepository::create(conn, args).await?;
    let mut response: ProductUnitResponse = unit.clone().into();

    if let Some(tiers) = req.tier_prices
        && !tiers.is_empty()
    {
        let tiers_to_create: Vec<(i32, rust_decimal::Decimal)> = tiers
            .into_iter()
            .map(|t| (t.min_quantity, t.price))
            .collect();

        let created_tiers =
            TierPriceRepository::insert_tiers(conn, unit.id, tiers_to_create).await?;
        response.tier_prices = Some(created_tiers.into_iter().map(|t| t.into()).collect());
    }

    Ok(response)
}

/// Update a product unit
pub async fn update_product_unit(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateProductUnitRequest>,
) -> Result<Json<ProductUnitResponse>, ApiError> {
    check_permission(&claims, "products:update")?;

    let mut tx = pool.begin().await?;
    let existing = sqlx::query_as::<_, crate::db::models::ProductUnit>(
        "SELECT * FROM product_units WHERE id=$1 FOR UPDATE",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if req
        .is_default
        .is_some_and(|flag| flag != existing.is_default)
        || req
            .unit_name
            .as_ref()
            .is_some_and(|name| name.trim().is_empty())
        || (existing.is_default
            && (req.is_active == Some(false)
                || req
                    .unit_name
                    .as_ref()
                    .is_some_and(|name| *name != existing.unit_name)
                || req
                    .conversion_factor
                    .is_some_and(|factor| factor != existing.conversion_factor)
                || req.level.is_some_and(|level| level != existing.level)
                || req
                    .barcode
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .is_some_and(|barcode| Some(barcode) != existing.barcode.as_deref())))
    {
        return Err(ApiError::BadRequest(
            "基础单位名称、条码和换算率由商品维护".into(),
        ));
    }

    let args = ProductUnitUpdateArgs {
        unit_name: req.unit_name.as_deref(),
        barcode: req.barcode.as_deref().filter(|b| !b.trim().is_empty()),
        conversion_factor: req.conversion_factor,
        level: req.level,
        description: req.description.as_deref(),
        price_multiplier: req.price_multiplier,
        is_purchasable: req.is_purchasable,
        is_salable: req.is_salable,
        is_default: req.is_default,
        is_active: req.is_active,
    };

    let unit = ProductUnitRepository::update(&mut tx, id, args).await?;
    let mut response: ProductUnitResponse = unit.clone().into();

    // Handle tier prices update if provided
    if let Some(tiers) = req.tier_prices {
        // First delete existing tier prices
        TierPriceRepository::delete_by_product_unit(&mut tx, id).await?;

        // Then create new ones if any
        if !tiers.is_empty() {
            let tiers_to_create: Vec<(i32, rust_decimal::Decimal)> = tiers
                .into_iter()
                .map(|t| (t.min_quantity, t.price))
                .collect();

            let created_tiers =
                TierPriceRepository::insert_tiers(&mut tx, id, tiers_to_create).await?;
            response.tier_prices = Some(created_tiers.into_iter().map(|t| t.into()).collect());
        } else {
            response.tier_prices = Some(Vec::new());
        }
    } else {
        // If not provided in update request, fetch existing ones to include in response
        let existing_tiers = TierPriceRepository::find_by_product_unit(&mut *tx, id).await?;
        if !existing_tiers.is_empty() {
            response.tier_prices = Some(existing_tiers.into_iter().map(|t| t.into()).collect());
        }
    }

    tx.commit().await?;
    Ok(Json(response))
}

/// Delete a product unit (soft delete)
pub async fn delete_product_unit(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "products:delete")?;

    // Check if unit exists
    let existing_unit = ProductUnitRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Product unit not found".to_string()))?;

    // Prevent deletion of default (system-generated) product unit
    if existing_unit.is_default {
        return Err(ApiError::BadRequest(
            "Cannot delete the default product unit. This unit is automatically managed by the system.".to_string(),
        ));
    }

    ProductUnitRepository::delete(&pool, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Batch create product units
pub async fn batch_create_product_units(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(units): Json<Vec<CreateProductUnitRequest>>,
) -> Result<(StatusCode, Json<Vec<ProductUnitResponse>>), ApiError> {
    check_permission(&claims, "products:create")?;

    let mut tx = pool.begin().await?;
    let mut responses = Vec::with_capacity(units.len());
    for req in units {
        responses.push(create_unit(&mut tx, req).await?);
    }
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(responses)))
}
