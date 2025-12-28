use crate::db::models::{
    CustomerGroup, DetailedPriceCalculationResult, DetailedPricingRuleInfo, ModifierType,
    PriceCalculationResult, PricingRule, PricingRuleInfo, Scope, TargetType, TierPrice,
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// ==================== Customer Groups ====================

#[derive(Debug, Deserialize)]
pub struct CreateCustomerGroupRequest {
    pub name: String,
    pub description: Option<String>,
    pub parent_group_id: Option<i64>,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkCreateCustomerGroupRequest {
    pub items: Vec<CreateCustomerGroupRequest>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCustomerGroupRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub parent_group_id: Option<Option<i64>>,
    pub color: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteCustomerGroupsRequest {
    pub ids: Vec<i64>,
}

#[derive(Debug, Serialize)]
pub struct CustomerGroupResponse {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub parent_group_id: Option<i64>,
    pub color: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<CustomerGroup> for CustomerGroupResponse {
    fn from(group: CustomerGroup) -> Self {
        Self {
            id: group.id,
            name: group.name,
            description: group.description,
            parent_group_id: group.parent_group_id,
            color: group.color,
            is_active: group.is_active,
            created_at: group.created_at,
            updated_at: group.updated_at,
        }
    }
}

// ==================== Tier Prices ====================

#[derive(Debug, Deserialize)]
pub struct CreateTierPriceRequest {
    pub product_unit_id: i64,
    pub min_quantity: i32,
    pub price: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTierPriceRequest {
    pub min_quantity: Option<i32>,
    pub price: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct BatchCreateTierPricesRequest {
    pub product_unit_id: i64,
    pub tiers: Vec<TierPriceInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierPriceInput {
    pub min_quantity: i32,
    pub price: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct DeleteTierPricesRequest {
    pub ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierPriceResponse {
    pub id: i64,
    pub product_unit_id: i64,
    pub min_quantity: i32,
    pub price: Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<TierPrice> for TierPriceResponse {
    fn from(tier: TierPrice) -> Self {
        Self {
            id: tier.id,
            product_unit_id: tier.product_unit_id,
            min_quantity: tier.min_quantity,
            price: tier.price,
            is_active: tier.is_active,
            created_at: tier.created_at,
            updated_at: tier.updated_at,
        }
    }
}

// ==================== Pricing Rules ====================

#[derive(Debug, Deserialize)]
pub struct CreatePricingRuleRequest {
    pub name: String,
    pub description: Option<String>,
    pub target_type: TargetType,
    pub target_id: i64,
    pub scope: Scope,
    pub scope_id: Option<i64>,
    pub modifier_type: ModifierType,
    pub modifier_value: Decimal,
    pub valid_from: Option<DateTime<Utc>>,
    pub valid_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct BulkCreatePricingRuleRequest {
    pub items: Vec<CreatePricingRuleRequest>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePricingRuleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub target_type: Option<TargetType>,
    pub target_id: Option<i64>,
    pub scope: Option<Scope>,
    pub scope_id: Option<Option<i64>>,
    pub modifier_type: Option<ModifierType>,
    pub modifier_value: Option<Decimal>,
    pub valid_from: Option<Option<DateTime<Utc>>>,
    pub valid_until: Option<Option<DateTime<Utc>>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct DeletePricingRulesRequest {
    pub ids: Vec<i64>,
}

#[derive(Debug, Serialize)]
pub struct PricingRuleResponse {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub target_type: TargetType,
    pub target_id: i64,
    pub scope: Scope,
    pub scope_id: Option<i64>,
    pub modifier_type: ModifierType,
    pub modifier_value: Decimal,
    pub valid_from: Option<DateTime<Utc>>,
    pub valid_until: Option<DateTime<Utc>>,
    pub priority: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<PricingRule> for PricingRuleResponse {
    fn from(rule: PricingRule) -> Self {
        Self {
            id: rule.id,
            name: rule.name,
            description: rule.description,
            target_type: rule.target_type,
            target_id: rule.target_id,
            scope: rule.scope,
            scope_id: rule.scope_id,
            modifier_type: rule.modifier_type,
            modifier_value: rule.modifier_value,
            valid_from: rule.valid_from,
            valid_until: rule.valid_until,
            priority: rule.priority,
            is_active: rule.is_active,
            created_at: rule.created_at,
            updated_at: rule.updated_at,
        }
    }
}

// ==================== Price Calculation ====================

#[derive(Debug, Deserialize)]
pub struct CalculatePriceRequest {
    pub product_unit_id: i64,
    pub quantity: i32,
    pub customer_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct BatchCalculatePriceRequest {
    pub items: Vec<CartItem>,
    pub customer_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CartItem {
    pub product_unit_id: i64,
    pub quantity: i32,
}

#[derive(Debug, Serialize)]
pub struct PriceCalculationResponse {
    pub final_price: Decimal,
    pub base_price: Decimal,
    pub tier_price: Option<Decimal>,
    pub applied_rule: Option<PricingRuleInfoResponse>,
}

impl From<PriceCalculationResult> for PriceCalculationResponse {
    fn from(result: PriceCalculationResult) -> Self {
        Self {
            final_price: result.final_price,
            base_price: result.base_price,
            tier_price: result.tier_price,
            applied_rule: result.applied_rule.map(Into::into),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DetailedPriceCalculationResponse {
    pub final_price: Decimal,
    pub base_price: Decimal,
    pub tier_price: Option<Decimal>,
    pub all_matched_rules: Vec<DetailedPricingRuleInfoResponse>,
    pub applied_rule: Option<PricingRuleInfoResponse>,
    pub overridden_count: usize,
    pub calculation_steps: Vec<String>,
}

impl From<DetailedPriceCalculationResult> for DetailedPriceCalculationResponse {
    fn from(result: DetailedPriceCalculationResult) -> Self {
        Self {
            final_price: result.final_price,
            base_price: result.base_price,
            tier_price: result.tier_price,
            all_matched_rules: result
                .all_matched_rules
                .into_iter()
                .map(Into::into)
                .collect(),
            applied_rule: result.applied_rule.map(Into::into),
            overridden_count: result.overridden_count,
            calculation_steps: result.calculation_steps,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PricingRuleInfoResponse {
    pub id: i64,
    pub name: String,
    pub priority: i32,
    pub modifier_type: ModifierType,
    pub modifier_value: Decimal,
}

impl From<PricingRuleInfo> for PricingRuleInfoResponse {
    fn from(info: PricingRuleInfo) -> Self {
        Self {
            id: info.id,
            name: info.name,
            priority: info.priority,
            modifier_type: info.modifier_type,
            modifier_value: info.modifier_value,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DetailedPricingRuleInfoResponse {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub priority: i32,
    pub target_type: TargetType,
    pub target_id: i64,
    pub scope: Scope,
    pub scope_id: Option<i64>,
    pub modifier_type: ModifierType,
    pub modifier_value: Decimal,
    pub is_applied: bool,
    pub result_price: Option<Decimal>,
}

impl From<DetailedPricingRuleInfo> for DetailedPricingRuleInfoResponse {
    fn from(info: DetailedPricingRuleInfo) -> Self {
        Self {
            id: info.id,
            name: info.name,
            description: info.description,
            priority: info.priority,
            target_type: info.target_type,
            target_id: info.target_id,
            scope: info.scope,
            scope_id: info.scope_id,
            modifier_type: info.modifier_type,
            modifier_value: info.modifier_value,
            is_applied: info.is_applied,
            result_price: info.result_price,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct BatchPriceCalculationResponse {
    pub items: Vec<PriceCalculationResponse>,
}
