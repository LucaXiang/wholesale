use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::customers::{CustomerCreateArgs, CustomerUpdateArgs};
use crate::db::repositories::{CustomerRepository, SearchableRepository};
use crate::dto::{
    Claims, CreateCustomerRequest, CustomerListRequest, CustomerResponse,
    PaginatedCustomerResponse, UpdateCustomerRequest,
};
use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};
use sqlx::PgPool;

/// GET /api/customers - Get all customers
pub async fn list_customers(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(params): Query<CustomerListRequest>,
) -> Result<Json<PaginatedCustomerResponse>, ApiError> {
    check_permission(&claims, "customers:read")?;

    let page = params.page.unwrap_or(1);
    let page_size = params.page_size.unwrap_or(10);

    let (customers, total) = CustomerRepository::find_with_filter(
        &pool,
        page,
        page_size,
        params.search,
        params.search_key,
        params.sort_by,
        params.sort_order,
    )
    .await?;

    let responses: Vec<CustomerResponse> = customers.into_iter().map(Into::into).collect();
    let total_pages = if page_size > 0 {
        (total as f64 / page_size as f64).ceil() as i64
    } else {
        1
    };

    Ok(Json(PaginatedCustomerResponse {
        items: responses,
        total,
        page,
        page_size,
        total_pages,
    }))
}

/// GET /api/customers/:id - Get customer by ID
pub async fn get_customer(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<CustomerResponse>, ApiError> {
    check_permission(&claims, "customers:read")?;

    let customer = CustomerRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Customer {} not found", id)))?;
    Ok(Json(customer.into()))
}

/// POST /api/customers - Create new customer
pub async fn create_customer(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<CreateCustomerRequest>,
) -> Result<Json<CustomerResponse>, ApiError> {
    check_permission(&claims, "customers:create")?;

    let args = CustomerCreateArgs {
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
        customer_group_id: payload.customer_group_id,
    };

    let customer = CustomerRepository::create(&pool, args).await?;

    Ok(Json(customer.into()))
}

/// PUT /api/customers/:id - Update customer (partial update)
pub async fn update_customer(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateCustomerRequest>,
) -> Result<Json<CustomerResponse>, ApiError> {
    check_permission(&claims, "customers:update")?;

    let args = CustomerUpdateArgs {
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
        customer_group_id: payload.customer_group_id,
        is_active: payload.is_active,
    };

    let customer = CustomerRepository::update(&pool, id, args).await?;

    Ok(Json(customer.into()))
}

/// DELETE /api/customers/:id - Delete customer (soft delete)
pub async fn delete_customer(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "customers:delete")?;

    CustomerRepository::delete(&pool, id).await?;
    Ok(Json(()))
}

#[derive(serde::Deserialize)]
pub struct BulkCreateCustomersRequest {
    pub items: Vec<CreateCustomerRequest>,
}

/// POST /api/customers/bulk - Bulk create customers
pub async fn create_customers_bulk(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<BulkCreateCustomersRequest>,
) -> Result<Json<Vec<CustomerResponse>>, ApiError> {
    check_permission(&claims, "customers:create")?;

    if payload.items.is_empty() {
        return Ok(Json(Vec::new()));
    }

    let args: Vec<CustomerCreateArgs> = payload
        .items
        .iter()
        .map(|item| CustomerCreateArgs {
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
            customer_group_id: item.customer_group_id,
        })
        .collect();

    let customers = CustomerRepository::create_bulk(&pool, args).await?;
    let responses: Vec<CustomerResponse> = customers.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

#[derive(serde::Deserialize)]
pub struct BulkDeleteCustomersRequest {
    pub ids: Vec<i64>,
}

/// DELETE /api/customers - Bulk delete customers
pub async fn delete_customers_bulk(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<BulkDeleteCustomersRequest>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "customers:delete")?;

    CustomerRepository::delete_bulk(&pool, &payload.ids).await?;
    Ok(Json(()))
}
