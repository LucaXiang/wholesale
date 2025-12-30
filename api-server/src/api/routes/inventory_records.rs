use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::inventory_records::{
    InventoryRecordCreateArgs, InventoryRecordUpdateArgs,
};
use crate::db::repositories::{InventoryRecordRepository, ProductRepository};
use crate::dto::{
    Claims, CreateInventoryRecordRequest, InventoryRecordListRequest, InventoryRecordResponse,
    PaginatedInventoryRecordResponse, UpdateInventoryRecordRequest,
};
use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};
use sqlx::PgPool;

/// GET /api/inventory-records - Get all inventory records
pub async fn list_inventory_records(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(query): Query<InventoryRecordListRequest>,
) -> Result<Json<PaginatedInventoryRecordResponse>, ApiError> {
    check_permission(&claims, "inventory:read")?;

    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    let (items, total) = InventoryRecordRepository::find_with_filter(
        &pool,
        page,
        page_size,
        query.search,
        query.search_key,
        query.sort_by,
        query.sort_order,
    )
    .await?;

    let total_pages = (total as f64 / page_size as f64).ceil() as i64;

    let response = PaginatedInventoryRecordResponse {
        items: items.into_iter().map(Into::into).collect(),
        total,
        page,
        page_size,
        total_pages,
    };

    Ok(Json(response))
}

/// GET /api/inventory-records/:id - Get inventory record by ID
pub async fn get_inventory_record(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<InventoryRecordResponse>, ApiError> {
    check_permission(&claims, "inventory:read")?;

    let record = InventoryRecordRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!(
            "Inventory record {} not found",
            id
        )))?;
    Ok(Json(record.into()))
}

/// GET /api/inventory-records/product/:product_id - Get inventory records by product ID
pub async fn get_inventory_records_by_product(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(product_id): Path<i64>,
) -> Result<Json<Vec<InventoryRecordResponse>>, ApiError> {
    check_permission(&claims, "inventory:read")?;

    let records = InventoryRecordRepository::find_by_product_id(&pool, product_id).await?;
    let responses: Vec<InventoryRecordResponse> = records.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

/// POST /api/inventory-records - Create new inventory record
pub async fn create_inventory_record(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<CreateInventoryRecordRequest>,
) -> Result<Json<InventoryRecordResponse>, ApiError> {
    check_permission(&claims, "inventory:create")?;

    // Validate record type
    if payload.record_type != "IN" && payload.record_type != "OUT" {
        return Err(ApiError::BadRequest(
            "Record type must be IN or OUT".to_string(),
        ));
    }

    // Validate quantity
    if payload.quantity <= 0 {
        return Err(ApiError::BadRequest(
            "Quantity must be positive".to_string(),
        ));
    }

    // Check if product exists
    let _product = ProductRepository::find_by_id(&pool, payload.product_id)
        .await?
        .ok_or(ApiError::NotFound(format!(
            "Product {} not found",
            payload.product_id
        )))?;

    // Begin transaction
    let mut tx = pool.begin().await?;

    // Create the record
    let args = InventoryRecordCreateArgs {
        product_id: payload.product_id,
        product_unit_id: payload.product_unit_id,
        record_type: &payload.record_type,
        quantity: payload.quantity,
        unit_price: payload.unit_price,
        total_price: payload.total_price,
        note: payload.note.as_deref(),
    };

    let record = InventoryRecordRepository::create_tx(&mut *tx, args).await?;

    // Update product stock
    let quantity_delta = if payload.record_type == "IN" {
        payload.quantity
    } else {
        -payload.quantity
    };

    ProductRepository::update_stock_tx(&mut *tx, payload.product_id, quantity_delta).await?;

    // Commit transaction
    tx.commit().await?;

    Ok(Json(record.into()))
}

/// PUT /api/inventory-records/:id - Update inventory record (partial update)
pub async fn update_inventory_record(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateInventoryRecordRequest>,
) -> Result<Json<InventoryRecordResponse>, ApiError> {
    check_permission(&claims, "inventory:update")?;

    // Get the existing record (needed for stock calculation)
    let existing = InventoryRecordRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!(
            "Inventory record {} not found",
            id
        )))?;

    // Validate record type if provided
    if let Some(ref record_type) = payload.record_type {
        if record_type != "IN" && record_type != "OUT" {
            return Err(ApiError::BadRequest(
                "Record type must be IN or OUT".to_string(),
            ));
        }
    }

    // Validate quantity if provided
    if let Some(quantity) = payload.quantity {
        if quantity <= 0 {
            return Err(ApiError::BadRequest(
                "Quantity must be positive".to_string(),
            ));
        }
    }

    // Calculate stock delta
    let old_delta = if existing.record_type == "IN" {
        existing.quantity
    } else {
        -existing.quantity
    };

    // Begin transaction
    let mut tx = pool.begin().await?;

    // Update the record
    let args = InventoryRecordUpdateArgs {
        record_type: payload.record_type.as_deref(),
        quantity: payload.quantity,
        unit_price: payload.unit_price,
        total_price: payload.total_price,
        note: payload.note.as_deref(),
    };

    let record = InventoryRecordRepository::update_tx(&mut *tx, id, args).await?;

    // Calculate new delta using updated record
    let new_delta = if record.record_type == "IN" {
        record.quantity
    } else {
        -record.quantity
    };

    let stock_adjustment = new_delta - old_delta;

    // Adjust product stock if changed
    if stock_adjustment != 0 {
        ProductRepository::update_stock_tx(&mut *tx, record.product_id, stock_adjustment).await?;
    }

    // Commit transaction
    tx.commit().await?;

    Ok(Json(record.into()))
}

/// DELETE /api/inventory-records/:id - Delete inventory record
pub async fn delete_inventory_record(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "inventory:delete")?;

    // Get the record to reverse stock changes
    let record = InventoryRecordRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!(
            "Inventory record {} not found",
            id
        )))?;

    // Calculate reverse stock delta
    let stock_reversal = if record.record_type == "IN" {
        -record.quantity
    } else {
        record.quantity
    };

    // Begin transaction
    let mut tx = pool.begin().await?;

    // Delete the record
    InventoryRecordRepository::delete_tx(&mut *tx, id).await?;

    // Reverse stock changes
    ProductRepository::update_stock_tx(&mut *tx, record.product_id, stock_reversal).await?;

    // Commit transaction
    tx.commit().await?;

    Ok(Json(()))
}
