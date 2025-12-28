use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::{
    CustomerGroupCreateArgs, CustomerGroupRepository, CustomerGroupUpdateArgs,
};
use crate::dto::pricing::{
    BulkCreateCustomerGroupRequest, CreateCustomerGroupRequest, CustomerGroupResponse,
    DeleteCustomerGroupsRequest, UpdateCustomerGroupRequest,
};
use crate::dto::Claims;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension, Json,
};
use sqlx::PgPool;

/// POST /api/customer-groups - Create new customer group
pub async fn create_customer_group(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CreateCustomerGroupRequest>,
) -> Result<(StatusCode, Json<CustomerGroupResponse>), ApiError> {
    check_permission(&claims, "customer_groups:create")?;

    // Validation
    if req.name.trim().is_empty() {
        return Err(ApiError::ValidationError(
            "Name cannot be empty".to_string(),
        ));
    }
    if req.name.len() > 100 {
        return Err(ApiError::ValidationError("Name too long".to_string()));
    }

    let args = CustomerGroupCreateArgs {
        name: &req.name,
        description: req.description.as_deref(),
        parent_group_id: req.parent_group_id,
        color: req.color.as_deref(),
    };

    let group = CustomerGroupRepository::create(&pool, args).await?;

    Ok((StatusCode::CREATED, Json(group.into())))
}

/// GET /api/customer-groups - List all active customer groups
pub async fn list_customer_groups(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<CustomerGroupResponse>>, ApiError> {
    check_permission(&claims, "customer_groups:read")?;

    let groups = CustomerGroupRepository::find_all(&pool).await?;
    let response = groups.into_iter().map(Into::into).collect();
    Ok(Json(response))
}

/// GET /api/customer-groups/hierarchy - List groups with hierarchy
pub async fn list_customer_groups_with_hierarchy(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<CustomerGroupResponse>>, ApiError> {
    check_permission(&claims, "customer_groups:read")?;

    let groups = CustomerGroupRepository::find_all_with_hierarchy(&pool).await?;
    let response = groups.into_iter().map(Into::into).collect();
    Ok(Json(response))
}

/// GET /api/customer-groups/:id - Get customer group by ID
pub async fn get_customer_group(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<CustomerGroupResponse>, ApiError> {
    check_permission(&claims, "customer_groups:read")?;

    let group = CustomerGroupRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!(
            "Customer group {} not found",
            id
        )))?;

    Ok(Json(group.into()))
}

/// GET /api/customer-groups/:id/ancestors - Get ancestor groups
pub async fn get_customer_group_ancestors(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<CustomerGroupResponse>>, ApiError> {
    check_permission(&claims, "customer_groups:read")?;

    let ancestors = CustomerGroupRepository::find_ancestors(&pool, id).await?;
    let response = ancestors.into_iter().map(Into::into).collect();
    Ok(Json(response))
}

/// GET /api/customer-groups/:id/descendants - Get descendant groups
pub async fn get_customer_group_descendants(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<CustomerGroupResponse>>, ApiError> {
    check_permission(&claims, "customer_groups:read")?;

    let descendants = CustomerGroupRepository::find_descendants(&pool, id).await?;
    let response = descendants.into_iter().map(Into::into).collect();
    Ok(Json(response))
}

/// PUT /api/customer-groups/:id - Update customer group
pub async fn update_customer_group(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateCustomerGroupRequest>,
) -> Result<Json<CustomerGroupResponse>, ApiError> {
    check_permission(&claims, "customer_groups:update")?;

    // Validation
    if let Some(name) = &req.name {
        if name.trim().is_empty() {
            return Err(ApiError::ValidationError(
                "Name cannot be empty".to_string(),
            ));
        }
        if name.len() > 100 {
            return Err(ApiError::ValidationError("Name too long".to_string()));
        }
    }

    // Prevent setting parent_group_id to self
    if let Some(Some(parent_id)) = req.parent_group_id {
        if parent_id == id {
            return Err(ApiError::ValidationError(
                "Cannot set parent group to self".to_string(),
            ));
        }
    }

    let args = CustomerGroupUpdateArgs {
        name: req.name.as_deref(),
        description: req.description.as_deref(),
        parent_group_id: req.parent_group_id,
        color: req.color.as_deref(),
        is_active: req.is_active,
    };

    let group = CustomerGroupRepository::update(&pool, id, args)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                ApiError::NotFound(format!("Customer group {} not found", id))
            }
            _ => ApiError::from(e),
        })?;

    Ok(Json(group.into()))
}

/// DELETE /api/customer-groups/:id - Delete customer group (soft delete)
pub async fn delete_customer_group(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "customer_groups:delete")?;

    CustomerGroupRepository::delete(&pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// DELETE /api/customer-groups - Bulk delete customer groups (hard delete)
pub async fn bulk_delete_customer_groups(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<DeleteCustomerGroupsRequest>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "customer_groups:delete")?;

    CustomerGroupRepository::delete_bulk(&pool, &payload.ids).await?;
    Ok(Json(()))
}

/// POST /api/customer-groups/bulk - Bulk create customer groups
pub async fn bulk_create_customer_groups(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<BulkCreateCustomerGroupRequest>,
) -> Result<Json<Vec<CustomerGroupResponse>>, ApiError> {
    check_permission(&claims, "customer_groups:create")?;

    if payload.items.is_empty() {
        return Ok(Json(Vec::new()));
    }

    // Validate all items first
    for item in &payload.items {
        if item.name.trim().is_empty() {
            return Err(ApiError::ValidationError(
                "Name cannot be empty".to_string(),
            ));
        }
        if item.name.len() > 100 {
            return Err(ApiError::ValidationError("Name too long".to_string()));
        }
    }

    let args: Vec<CustomerGroupCreateArgs<'_>> = payload
        .items
        .iter()
        .map(|item| CustomerGroupCreateArgs {
            name: &item.name,
            description: item.description.as_deref(),
            parent_group_id: item.parent_group_id,
            color: item.color.as_deref(),
        })
        .collect();

    let groups = CustomerGroupRepository::create_bulk(&pool, args).await?;

    let responses: Vec<CustomerGroupResponse> = groups.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}
