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
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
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

    // Check for duplicate barcode if provided
    if let Some(ref barcode) = req.barcode {
        if !barcode.is_empty() {
            if let Ok(Some(_)) = ProductUnitRepository::find_by_barcode(&pool, barcode).await {
                return Err(ApiError::Conflict(
                    "A product unit with this barcode already exists".to_string(),
                ));
            }
        }
    }

    let args = ProductUnitCreateArgs {
        product_id: req.product_id,
        unit_name: &req.unit_name,
        barcode: req.barcode.as_deref(),
        conversion_factor: req.conversion_factor,
        level: req.level,
        description: req.description.as_deref(),
        price_multiplier: req.price_multiplier,
        is_purchasable: req.is_purchasable,
        is_salable: req.is_salable,
        is_default: req.is_default,
    };

    let unit = ProductUnitRepository::create(&pool, args).await?;
    let mut response: ProductUnitResponse = unit.clone().into();

    if let Some(tiers) = req.tier_prices {
        if !tiers.is_empty() {
            let tiers_to_create: Vec<(i32, rust_decimal::Decimal)> = tiers
                .into_iter()
                .map(|t| (t.min_quantity, t.price))
                .collect();
            
            let created_tiers = TierPriceRepository::create_batch(&pool, unit.id, tiers_to_create).await?;
            response.tier_prices = Some(created_tiers.into_iter().map(|t| t.into()).collect());
        }
    }

    Ok((StatusCode::CREATED, Json(response)))
}

/// Update a product unit
pub async fn update_product_unit(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateProductUnitRequest>,
) -> Result<Json<ProductUnitResponse>, ApiError> {
    check_permission(&claims, "products:update")?;

    // Check if unit exists
    let existing_unit = ProductUnitRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Product unit not found".to_string()))?;

    // Prevent modification of default (system-generated) product unit
    if existing_unit.is_default {
        return Err(ApiError::BadRequest(
            "Cannot modify the default product unit. This unit is automatically managed by the system.".to_string(),
        ));
    }

    // Check for duplicate barcode if provided and changed
    if let Some(ref barcode) = req.barcode {
        if !barcode.is_empty() {
            if let Ok(Some(existing)) = ProductUnitRepository::find_by_barcode(&pool, barcode).await
            {
                if existing.id != id {
                    return Err(ApiError::Conflict(
                        "A product unit with this barcode already exists".to_string(),
                    ));
                }
            }
        }
    }

    let args = ProductUnitUpdateArgs {
        unit_name: req.unit_name.as_deref(),
        barcode: req.barcode.as_deref(),
        conversion_factor: req.conversion_factor,
        level: req.level,
        description: req.description.as_deref(),
        price_multiplier: req.price_multiplier,
        is_purchasable: req.is_purchasable,
        is_salable: req.is_salable,
        is_default: req.is_default,
        is_active: req.is_active,
    };

    let unit = ProductUnitRepository::update(&pool, id, args).await?;
    let mut response: ProductUnitResponse = unit.clone().into();

    // Handle tier prices update if provided
    if let Some(tiers) = req.tier_prices {
        // First delete existing tier prices
        TierPriceRepository::delete_by_product_unit(&pool, id).await?;
        
        // Then create new ones if any
        if !tiers.is_empty() {
            let tiers_to_create: Vec<(i32, rust_decimal::Decimal)> = tiers
                .into_iter()
                .map(|t| (t.min_quantity, t.price))
                .collect();
            
            let created_tiers = TierPriceRepository::create_batch(&pool, id, tiers_to_create).await?;
            response.tier_prices = Some(created_tiers.into_iter().map(|t| t.into()).collect());
        } else {
            response.tier_prices = Some(Vec::new());
        }
    } else {
        // If not provided in update request, fetch existing ones to include in response
        let existing_tiers = TierPriceRepository::find_by_product_unit(&pool, id).await?;
        if !existing_tiers.is_empty() {
            response.tier_prices = Some(existing_tiers.into_iter().map(|t| t.into()).collect());
        }
    }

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

    // Validate barcodes are unique
    let barcodes: Vec<String> = units
        .iter()
        .filter_map(|u| u.barcode.clone())
        .filter(|b| !b.is_empty())
        .collect();

    if !barcodes.is_empty() {
        let existing = ProductUnitRepository::find_by_barcode(&pool, &barcodes[0]).await?;
        if existing.is_some() {
            return Err(ApiError::Conflict(
                "One or more barcodes already exist".to_string(),
            ));
        }
    }

    let args: Vec<ProductUnitCreateArgs> = units
        .iter()
        .map(|req| ProductUnitCreateArgs {
            product_id: req.product_id,
            unit_name: &req.unit_name,
            barcode: req.barcode.as_deref(),
            conversion_factor: req.conversion_factor,
            level: req.level,
            description: req.description.as_deref(),
            price_multiplier: req.price_multiplier,
            is_purchasable: req.is_purchasable,
            is_salable: req.is_salable,
            is_default: req.is_default,
        })
        .collect();

    let created = ProductUnitRepository::create_bulk(&pool, args).await?;
    let responses: Vec<ProductUnitResponse> = created.into_iter().map(|u| u.into()).collect();

    Ok((StatusCode::CREATED, Json(responses)))
}
