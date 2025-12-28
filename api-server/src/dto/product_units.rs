use crate::db::models::ProductUnit;
use crate::dto::pricing::{TierPriceInput, TierPriceResponse};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Response DTO for ProductUnit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductUnitResponse {
    pub id: i64,
    pub product_id: i64,
    pub unit_name: String,
    pub barcode: Option<String>,
    pub conversion_factor: Decimal,
    pub level: i32,
    pub description: Option<String>,
    pub price_multiplier: Decimal,
    pub is_purchasable: bool,
    pub is_salable: bool,
    pub is_default: bool,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
    pub tier_prices: Option<Vec<TierPriceResponse>>,
}

impl From<ProductUnit> for ProductUnitResponse {
    fn from(unit: ProductUnit) -> Self {
        Self {
            id: unit.id,
            product_id: unit.product_id,
            unit_name: unit.unit_name,
            barcode: unit.barcode,
            conversion_factor: unit.conversion_factor,
            level: unit.level,
            description: unit.description,
            price_multiplier: unit.price_multiplier,
            is_purchasable: unit.is_purchasable,
            is_salable: unit.is_salable,
            is_default: unit.is_default,
            is_active: unit.is_active,
            created_at: unit.created_at.to_rfc3339(),
            updated_at: unit.updated_at.to_rfc3339(),
            tier_prices: None,
        }
    }
}

/// Request DTO for creating ProductUnit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProductUnitRequest {
    pub product_id: i64,
    pub unit_name: String,
    pub barcode: Option<String>,
    pub conversion_factor: Decimal,
    pub level: i32,
    pub description: Option<String>,
    pub price_multiplier: Option<Decimal>,
    pub is_purchasable: Option<bool>,
    pub is_salable: Option<bool>,
    pub is_default: Option<bool>,
    pub tier_prices: Option<Vec<TierPriceInput>>,
}

/// Request DTO for updating ProductUnit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProductUnitRequest {
    pub unit_name: Option<String>,
    pub barcode: Option<String>,
    pub conversion_factor: Option<Decimal>,
    pub level: Option<i32>,
    pub description: Option<String>,
    pub price_multiplier: Option<Decimal>,
    pub is_purchasable: Option<bool>,
    pub is_salable: Option<bool>,
    pub is_default: Option<bool>,
    pub is_active: Option<bool>,
    pub tier_prices: Option<Vec<TierPriceInput>>,
}
