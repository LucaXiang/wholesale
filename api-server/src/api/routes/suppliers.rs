use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::{
    SearchableRepository, SupplierCreateArgs, SupplierRepository, SupplierUpdateArgs,
};
use crate::dto::{
    BulkCreateSupplierRequest, CreateSupplierRequest, Claims, DeleteSuppliersRequest,
    PaginatedSupplierResponse, SupplierListRequest, SupplierResponse, UpdateSupplierRequest,
};
use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};
use sqlx::PgPool;

/// GET /api/suppliers - Get all suppliers
pub async fn list_suppliers(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(params): Query<SupplierListRequest>,
) -> Result<Json<PaginatedSupplierResponse>, ApiError> {
    check_permission(&claims, "suppliers:read")?;

    let page = params.page.unwrap_or(1);
    let page_size = params.page_size.unwrap_or(10);

    let (suppliers, total) = SupplierRepository::find_with_filter(
        &pool,
        page,
        page_size,
        params.search,
        params.search_key,
        params.sort_by,
        params.sort_order,
    )
    .await?;

    let responses: Vec<SupplierResponse> = suppliers.into_iter().map(Into::into).collect();
    let total_pages = if page_size > 0 {
        (total as f64 / page_size as f64).ceil() as i64
    } else {
        1
    };

    Ok(Json(PaginatedSupplierResponse {
        items: responses,
        total,
        page,
        page_size,
        total_pages,
    }))
}

/// GET /api/suppliers/:id - Get supplier by ID
pub async fn get_supplier(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<SupplierResponse>, ApiError> {
    check_permission(&claims, "suppliers:read")?;

    let supplier = SupplierRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Supplier {} not found", id)))?;
    Ok(Json(supplier.into()))
}

/// POST /api/suppliers - Create new supplier
pub async fn create_supplier(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<CreateSupplierRequest>,
) -> Result<Json<SupplierResponse>, ApiError> {
    check_permission(&claims, "suppliers:create")?;

    let args = SupplierCreateArgs {
        name: &payload.name,
        contact_person: payload.contact_person.as_deref(),
        phone: payload.phone.as_deref(),
        email: payload.email.as_deref(),
        address: payload.address.as_deref(),
        nif: payload.nif.as_deref(),
        postal_code: payload.postal_code.as_deref(),
        city: payload.city.as_deref(),
        province: payload.province.as_deref(),
        country: payload.country.as_deref(),
    };

    let supplier = SupplierRepository::create(&pool, args).await?;

    Ok(Json(supplier.into()))
}

/// PUT /api/suppliers/:id - Update supplier (partial update)
pub async fn update_supplier(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateSupplierRequest>,
) -> Result<Json<SupplierResponse>, ApiError> {
    check_permission(&claims, "suppliers:update")?;

    let args = SupplierUpdateArgs {
        name: payload.name.as_deref(),
        contact_person: payload.contact_person.as_deref(),
        phone: payload.phone.as_deref(),
        email: payload.email.as_deref(),
        address: payload.address.as_deref(),
        nif: payload.nif.as_deref(),
        postal_code: payload.postal_code.as_deref(),
        city: payload.city.as_deref(),
        province: payload.province.as_deref(),
        country: payload.country.as_deref(),
    };

    let supplier = SupplierRepository::update(&pool, id, args).await?;

    Ok(Json(supplier.into()))
}

/// DELETE /api/suppliers/:id - Delete supplier (soft delete)
pub async fn delete_supplier(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "suppliers:delete")?;

    SupplierRepository::delete(&pool, id).await?;
    Ok(Json(()))
}

/// DELETE /api/suppliers - Bulk delete suppliers (soft delete)
pub async fn bulk_delete_suppliers(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<DeleteSuppliersRequest>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "suppliers:delete")?;

    SupplierRepository::delete_bulk(&pool, &payload.ids).await?;
    Ok(Json(()))
}

/// POST /api/suppliers/bulk - Bulk create suppliers
pub async fn bulk_create_suppliers(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<BulkCreateSupplierRequest>,
) -> Result<Json<Vec<SupplierResponse>>, ApiError> {
    check_permission(&claims, "suppliers:create")?;

    if payload.items.is_empty() {
        return Ok(Json(Vec::new()));
    }

    let args: Vec<SupplierCreateArgs<'_>> = payload
        .items
        .iter()
        .map(|item| SupplierCreateArgs {
            name: &item.name,
            contact_person: item.contact_person.as_deref(),
            phone: item.phone.as_deref(),
            email: item.email.as_deref(),
            address: item.address.as_deref(),
            nif: item.nif.as_deref(),
            postal_code: item.postal_code.as_deref(),
            city: item.city.as_deref(),
            province: item.province.as_deref(),
            country: item.country.as_deref(),
        })
        .collect();

    let suppliers = SupplierRepository::create_bulk(&pool, args).await?;

    let responses: Vec<SupplierResponse> = suppliers.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}
