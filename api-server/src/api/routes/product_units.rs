use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::{ProductUnitCreateArgs, ProductUnitRepository, ProductUnitUpdateArgs};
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
    let responses: Vec<ProductUnitResponse> = units.into_iter().map(|u| u.into()).collect();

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

    Ok(Json(unit.into()))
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

    Ok(Json(unit.into()))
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

    Ok(Json(unit.into()))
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

    Ok((StatusCode::CREATED, Json(unit.into())))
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
    ProductUnitRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Product unit not found".to_string()))?;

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

    Ok(Json(unit.into()))
}

/// Delete a product unit (soft delete)
pub async fn delete_product_unit(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "products:delete")?;

    // Check if unit exists
    ProductUnitRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound("Product unit not found".to_string()))?;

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

    let created = ProductUnitRepository::create_batch(&pool, args).await?;
    let responses: Vec<ProductUnitResponse> = created.into_iter().map(|u| u.into()).collect();

    Ok((StatusCode::CREATED, Json(responses)))
}
