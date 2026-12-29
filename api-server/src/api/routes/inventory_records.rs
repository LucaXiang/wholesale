use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::InventoryRecordRepository;
use crate::dto::{
    Claims, CreateInventoryRecordRequest, InventoryRecordListRequest, InventoryRecordResponse,
    PaginatedInventoryRecordResponse, UpdateInventoryRecordRequest,
};
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
};
use sqlx::PgPool;

/// GET /api/inventory-records - Get all inventory records
pub async fn list_inventory_records(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(query): Query<InventoryRecordListRequest>,
) -> Result<Json<PaginatedInventoryRecordResponse>, ApiError> {
    check_permission(&claims, "inventory:read")?;

    let (page, page_size) = super::pagination(query.page, query.page_size, 20)?;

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

    let total_pages = (total + page_size - 1) / page_size;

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

    validate_price(payload.unit_price)?;
    Ok(Json(
        InventoryRecordRepository::create(&pool, payload)
            .await?
            .into(),
    ))
}

/// PUT /api/inventory-records/:id - Update inventory record (partial update)
pub async fn update_inventory_record(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateInventoryRecordRequest>,
) -> Result<Json<InventoryRecordResponse>, ApiError> {
    check_permission(&claims, "inventory:update")?;

    // Validate record type if provided
    if let Some(ref record_type) = payload.record_type
        && record_type != "IN"
        && record_type != "OUT"
    {
        return Err(ApiError::BadRequest(
            "Record type must be IN or OUT".to_string(),
        ));
    }

    // Validate quantity if provided
    if let Some(quantity) = payload.quantity
        && quantity <= 0
    {
        return Err(ApiError::BadRequest(
            "Quantity must be positive".to_string(),
        ));
    }

    if let Some(price) = payload.unit_price {
        validate_price(price)?;
    }
    Ok(Json(
        InventoryRecordRepository::update(&pool, id, payload)
            .await?
            .into(),
    ))
}

/// DELETE /api/inventory-records/:id - Delete inventory record
pub async fn delete_inventory_record(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "inventory:delete")?;

    InventoryRecordRepository::delete(&pool, id).await?;
    Ok(Json(()))
}

fn validate_price(price: rust_decimal::Decimal) -> Result<(), ApiError> {
    if price.is_sign_negative() || price.normalize().scale() > 2 {
        return Err(ApiError::ValidationError(
            "单价必须为非负数，最多两位小数".into(),
        ));
    }
    Ok(())
}
