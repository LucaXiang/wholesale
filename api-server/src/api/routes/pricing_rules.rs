use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::models::{Scope, TargetType};
use crate::db::repositories::{
    PricingRuleCreateArgs, PricingRuleRepository, PricingRuleUpdateArgs,
};
use crate::dto::Claims;
use crate::dto::pricing::{
    BulkCreatePricingRuleRequest, CreatePricingRuleRequest, DeletePricingRulesRequest,
    PricingRuleResponse, UpdatePricingRuleRequest,
};
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use sqlx::PgPool;

#[derive(Debug, Deserialize)]
pub struct PricingRuleQuery {
    pub target_type: Option<TargetType>,
    pub target_id: Option<i64>,
    pub scope: Option<Scope>,
    pub scope_id: Option<i64>,
}

/// POST /api/pricing-rules - Create new pricing rule
pub async fn create_pricing_rule(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(req): Json<CreatePricingRuleRequest>,
) -> Result<(StatusCode, Json<PricingRuleResponse>), ApiError> {
    check_permission(&claims, "pricing_rules:create")?;

    // Validation
    if req.name.trim().is_empty() {
        return Err(ApiError::ValidationError(
            "Name cannot be empty".to_string(),
        ));
    }
    if req.name.len() > 255 {
        return Err(ApiError::ValidationError("Name too long".to_string()));
    }

    // Validate scope_id based on scope
    match req.scope {
        Scope::Global => {
            if req.scope_id.is_some() {
                return Err(ApiError::ValidationError(
                    "Global scope cannot have scope_id".to_string(),
                ));
            }
        }
        Scope::Category | Scope::Tag | Scope::Product => {
            if req.scope_id.is_none() {
                return Err(ApiError::ValidationError(format!(
                    "{:?} scope requires scope_id",
                    req.scope
                )));
            }
        }
    }

    let args = PricingRuleCreateArgs {
        name: &req.name,
        description: req.description.as_deref(),
        target_type: req.target_type,
        target_id: req.target_id,
        scope: req.scope,
        scope_id: req.scope_id,
        modifier_type: req.modifier_type,
        modifier_value: req.modifier_value,
        valid_from: req.valid_from,
        valid_until: req.valid_until,
    };

    let rule = PricingRuleRepository::create(&pool, args).await?;

    Ok((StatusCode::CREATED, Json(rule.into())))
}

/// GET /api/pricing-rules - List pricing rules (with optional filters)
pub async fn list_pricing_rules(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(query): Query<PricingRuleQuery>,
) -> Result<Json<Vec<PricingRuleResponse>>, ApiError> {
    check_permission(&claims, "pricing_rules:read")?;

    let rules = if let (Some(target_type), Some(target_id)) = (query.target_type, query.target_id) {
        PricingRuleRepository::find_by_target(&pool, target_type, target_id).await?
    } else if let (Some(scope), scope_id) = (query.scope, query.scope_id) {
        PricingRuleRepository::find_by_scope(&pool, scope, scope_id).await?
    } else {
        PricingRuleRepository::find_all(&pool).await?
    };

    let response = rules.into_iter().map(Into::into).collect();
    Ok(Json(response))
}

/// GET /api/pricing-rules/:id - Get pricing rule by ID
pub async fn get_pricing_rule(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<PricingRuleResponse>, ApiError> {
    check_permission(&claims, "pricing_rules:read")?;

    let rule = PricingRuleRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Pricing rule {} not found", id)))?;

    Ok(Json(rule.into()))
}

/// PUT /api/pricing-rules/:id - Update pricing rule
pub async fn update_pricing_rule(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdatePricingRuleRequest>,
) -> Result<Json<PricingRuleResponse>, ApiError> {
    check_permission(&claims, "pricing_rules:update")?;

    // Validation
    if let Some(name) = &req.name {
        if name.trim().is_empty() {
            return Err(ApiError::ValidationError(
                "Name cannot be empty".to_string(),
            ));
        }
        if name.len() > 255 {
            return Err(ApiError::ValidationError("Name too long".to_string()));
        }
    }

    // Validate scope_id consistency if scope is being updated
    if let Some(scope) = req.scope {
        match scope {
            Scope::Global => {
                if let Some(Some(_)) = req.scope_id {
                    return Err(ApiError::ValidationError(
                        "Global scope cannot have scope_id".to_string(),
                    ));
                }
            }
            Scope::Category | Scope::Tag | Scope::Product => {
                if req.scope_id == Some(None) {
                    return Err(ApiError::ValidationError(format!(
                        "{:?} scope requires scope_id",
                        scope
                    )));
                }
            }
        }
    }

    let args = PricingRuleUpdateArgs {
        name: req.name.as_deref(),
        description: req.description.as_deref(),
        target_type: req.target_type,
        target_id: req.target_id,
        scope: req.scope,
        scope_id: req.scope_id,
        modifier_type: req.modifier_type,
        modifier_value: req.modifier_value,
        valid_from: req.valid_from,
        valid_until: req.valid_until,
        is_active: req.is_active,
    };

    let rule = PricingRuleRepository::update(&pool, id, args)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                ApiError::NotFound(format!("Pricing rule {} not found", id))
            }
            _ => ApiError::from(e),
        })?;

    Ok(Json(rule.into()))
}

/// DELETE /api/pricing-rules/:id - Delete pricing rule (soft delete)
pub async fn delete_pricing_rule(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    check_permission(&claims, "pricing_rules:delete")?;

    PricingRuleRepository::delete(&pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// DELETE /api/pricing-rules - Bulk delete pricing rules (hard delete)
pub async fn bulk_delete_pricing_rules(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<DeletePricingRulesRequest>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "pricing_rules:delete")?;

    PricingRuleRepository::delete_bulk(&pool, &payload.ids).await?;
    Ok(Json(()))
}

/// POST /api/pricing-rules/bulk - Bulk create pricing rules
pub async fn bulk_create_pricing_rules(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<BulkCreatePricingRuleRequest>,
) -> Result<Json<Vec<PricingRuleResponse>>, ApiError> {
    check_permission(&claims, "pricing_rules:create")?;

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
        if item.name.len() > 255 {
            return Err(ApiError::ValidationError("Name too long".to_string()));
        }

        // Validate scope_id based on scope
        match item.scope {
            Scope::Global => {
                if item.scope_id.is_some() {
                    return Err(ApiError::ValidationError(
                        "Global scope cannot have scope_id".to_string(),
                    ));
                }
            }
            Scope::Category | Scope::Tag | Scope::Product => {
                if item.scope_id.is_none() {
                    return Err(ApiError::ValidationError(format!(
                        "{:?} scope requires scope_id",
                        item.scope
                    )));
                }
            }
        }
    }

    let args: Vec<PricingRuleCreateArgs<'_>> = payload
        .items
        .iter()
        .map(|item| PricingRuleCreateArgs {
            name: &item.name,
            description: item.description.as_deref(),
            target_type: item.target_type,
            target_id: item.target_id,
            scope: item.scope,
            scope_id: item.scope_id,
            modifier_type: item.modifier_type,
            modifier_value: item.modifier_value,
            valid_from: item.valid_from,
            valid_until: item.valid_until,
        })
        .collect();

    let rules = PricingRuleRepository::create_bulk(&pool, args).await?;

    let responses: Vec<PricingRuleResponse> = rules.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}
