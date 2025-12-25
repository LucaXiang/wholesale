use crate::api::error::ApiError;
use crate::db::repositories::customers::{CustomerCreateArgs, CustomerUpdateArgs};
use crate::db::repositories::CustomerRepository;
use crate::dto::{CreateCustomerRequest, CustomerResponse, UpdateCustomerRequest};
use axum::{
    extract::{Path, State},
    Json,
};
use sqlx::PgPool;

/// GET /api/customers - Get all customers
pub async fn list_customers(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<CustomerResponse>>, ApiError> {
    let customers = CustomerRepository::find_all(&pool).await?;
    let responses: Vec<CustomerResponse> = customers.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

/// GET /api/customers/:id - Get customer by ID
pub async fn get_customer(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<CustomerResponse>, ApiError> {
    let customer = CustomerRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Customer {} not found", id)))?;
    Ok(Json(customer.into()))
}

/// POST /api/customers - Create new customer
pub async fn create_customer(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateCustomerRequest>,
) -> Result<Json<CustomerResponse>, ApiError> {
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
    };

    let customer = CustomerRepository::create(&pool, args).await?;

    Ok(Json(customer.into()))
}

/// PUT /api/customers/:id - Update customer (partial update)
pub async fn update_customer(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateCustomerRequest>,
) -> Result<Json<CustomerResponse>, ApiError> {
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
    };

    let customer = CustomerRepository::update(&pool, id, args).await?;

    Ok(Json(customer.into()))
}

/// DELETE /api/customers/:id - Delete customer (soft delete)
pub async fn delete_customer(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    CustomerRepository::delete(&pool, id).await?;
    Ok(Json(()))
}
