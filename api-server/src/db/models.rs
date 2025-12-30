use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// User model for authentication
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub permissions: serde_json::Value,
    // customer_group_id removed
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Category model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// Get permissions as a vector of strings
    pub fn get_permissions(&self) -> Vec<String> {
        self.permissions
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Check if user has a specific permission
    pub fn has_permission(&self, permission: &str) -> bool {
        let perms = self.get_permissions();
        perms.contains(&"*".to_string()) || perms.contains(&permission.to_string())
    }
}

/// Supplier model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Supplier {
    pub id: i64,
    pub name: String,
    pub contact_person: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    // Tax fields
    pub nif: Option<String>,
    pub postal_code: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub country: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Customer model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub contact_person: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    // Tax fields
    pub nif: Option<String>,
    pub postal_code: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub country: Option<String>,
    pub customer_group_id: Option<i64>, // Customer group association
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Product model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Product {
    pub id: i64,
    pub supplier_id: i64,
    pub name: String,
    pub sku: String,
    pub product_id: i64,
    pub barcode: Option<String>, // Changed to Option (barcode moved to product_units)
    pub description: Option<String>,
    pub tax_rate: i32,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub price: rust_decimal::Decimal,
    pub stock_quantity: i32,
    pub category_id: i64,
    pub sub_category: Option<String>,
    pub base_unit: String,       // New: base unit (e.g., "个", "kg")
    pub name_es: Option<String>, // Spanish name
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub cost_price: rust_decimal::Decimal, // Moving weighted average cost
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Product with relations (supplier_name, category_name)
/// Used for optimized queries that JOIN with suppliers and categories
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProductWithRelations {
    // Product fields
    pub id: i64,
    pub supplier_id: i64,
    pub name: String,
    pub sku: String,
    pub product_id: i64,
    pub barcode: Option<String>,
    pub description: Option<String>,
    pub tax_rate: i32,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub price: rust_decimal::Decimal,
    pub stock_quantity: i32,
    pub category_id: i64,
    pub sub_category: Option<String>,
    pub base_unit: String,
    pub name_es: Option<String>,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub cost_price: rust_decimal::Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    // Related fields
    pub supplier_name: String,
    pub category_name: String,
}

/// Product unit model
/// Represents different packaging units and their conversion factors
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProductUnit {
    pub id: i64,
    pub product_id: i64,
    pub unit_name: String,
    pub barcode: Option<String>,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub conversion_factor: rust_decimal::Decimal,
    pub level: i32,
    pub description: Option<String>,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub price_multiplier: rust_decimal::Decimal,
    pub is_purchasable: bool,
    pub is_salable: bool,
    pub is_default: bool,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Tag model - predefined tags for product units
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub is_system: bool,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Product unit tag association (many-to-many junction)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProductUnitTag {
    pub product_unit_id: i64,
    pub tag_id: i64,
    pub created_at: DateTime<Utc>,
}

/// Tag with usage count
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TagWithUsage {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub is_system: bool,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub usage_count: i64,
}

/// Inventory record model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InventoryRecord {
    pub id: i64,
    pub product_id: i64,
    pub product_unit_id: Option<i64>,
    pub record_type: String,
    pub quantity: i32,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub unit_price: rust_decimal::Decimal,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub total_price: rust_decimal::Decimal,
    pub note: Option<String>,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub cost_after_transaction: Option<rust_decimal::Decimal>, // Cost price snapshot after transaction
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Inventory record with product details
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InventoryRecordWithProduct {
    pub id: i64,
    pub product_id: i64,
    pub product_unit_id: Option<i64>,
    pub record_type: String,
    pub quantity: i32,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub unit_price: rust_decimal::Decimal,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub total_price: rust_decimal::Decimal,
    pub note: Option<String>,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub cost_after_transaction: Option<rust_decimal::Decimal>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    // Joined fields
    pub product_name: String,
    pub product_sku: String,
}

// ==================== Pricing System Models ====================

/// Customer group model - supports hierarchical structure
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CustomerGroup {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub parent_group_id: Option<i64>, // Supports hierarchy
    pub color: Option<String>,        // UI display color
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl CustomerGroup {
    /// Check if this group is a descendant of another group
    pub fn is_descendant_of(&self, ancestor_id: i64) -> bool {
        if let Some(parent_id) = self.parent_group_id {
            parent_id == ancestor_id
            // Note: For deeper hierarchy checking, use database function
        } else {
            false
        }
    }
}

/// Tier price model - quantity-based pricing for product units
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TierPrice {
    pub id: i64,
    pub product_unit_id: i64,
    pub min_quantity: i32,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub price: rust_decimal::Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Target type for pricing rules
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "target_type_enum", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TargetType {
    Group,    // Customer group
    Customer, // Specific customer
}

/// Scope of pricing rules
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "scope_enum", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Scope {
    Global,   // All products
    Category, // Specific category
    Tag,      // Products with specific tag
    Product,  // Specific product
}

/// Modifier type for price adjustment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "modifier_type_enum", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModifierType {
    Percentage,  // Percentage adjustment (e.g., -10% = 10% discount)
    FixedAmount, // Fixed amount adjustment (e.g., -5.00 = reduce by 5.00)
}

/// Pricing rule model - unified 9-tier priority system
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PricingRule {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,

    // Rule target (who it applies to)
    pub target_type: TargetType,
    pub target_id: i64, // customer_group_id or customer_id

    // Rule scope (what products it applies to)
    pub scope: Scope,
    pub scope_id: Option<i64>, // category_id / tag_id / product_id (NULL for GLOBAL)

    // Price modifier
    pub modifier_type: ModifierType,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub modifier_value: rust_decimal::Decimal,

    // Optional time constraints
    pub valid_from: Option<DateTime<Utc>>,
    pub valid_until: Option<DateTime<Utc>>,

    // Priority (1-9, automatically calculated)
    pub priority: i32,

    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PricingRule {
    /// Calculate priority based on target_type and scope
    /// Priority levels (low to high):
    /// 1. Base price (no rule)
    /// 2. GROUP + GLOBAL
    /// 3. GROUP + CATEGORY
    /// 4. GROUP + TAG
    /// 5. GROUP + PRODUCT
    /// 6. CUSTOMER + GLOBAL
    /// 7. CUSTOMER + CATEGORY
    /// 8. CUSTOMER + TAG
    /// 9. CUSTOMER + PRODUCT (highest)
    pub fn calculate_priority(&self) -> i32 {
        match (self.target_type, self.scope) {
            (TargetType::Group, Scope::Global) => 2,
            (TargetType::Group, Scope::Category) => 3,
            (TargetType::Group, Scope::Tag) => 4,
            (TargetType::Group, Scope::Product) => 5,
            (TargetType::Customer, Scope::Global) => 6,
            (TargetType::Customer, Scope::Category) => 7,
            (TargetType::Customer, Scope::Tag) => 8,
            (TargetType::Customer, Scope::Product) => 9,
        }
    }

    /// Check if this rule is currently valid (time-wise)
    pub fn is_time_valid(&self) -> bool {
        let now = Utc::now();

        if let Some(from) = self.valid_from {
            if now < from {
                return false;
            }
        }

        if let Some(until) = self.valid_until {
            if now > until {
                return false;
            }
        }

        true
    }

    /// Apply this rule's modifier to a base price
    pub fn apply_modifier(&self, base_price: rust_decimal::Decimal) -> rust_decimal::Decimal {
        use rust_decimal::Decimal;

        let modified = match self.modifier_type {
            ModifierType::Percentage => {
                // percentage: final = base * (1 + modifier/100)
                // e.g., modifier = -10 => final = base * 0.9
                let multiplier = Decimal::ONE + (self.modifier_value / Decimal::from(100));
                base_price * multiplier
            }
            ModifierType::FixedAmount => {
                // fixed amount: final = base + modifier
                // e.g., modifier = -5.00 => final = base - 5.00
                base_price + self.modifier_value
            }
        };

        // Ensure price is not negative
        if modified < Decimal::ZERO {
            Decimal::ZERO
        } else {
            modified
        }
    }
}

/// Price calculation result (standard version - lightweight)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceCalculationResult {
    /// Final calculated price after all modifiers
    pub final_price: rust_decimal::Decimal,

    /// Base price from product unit
    pub base_price: rust_decimal::Decimal,

    /// Tier price if applicable (based on quantity)
    pub tier_price: Option<rust_decimal::Decimal>,

    /// The winning rule that was applied (if any)
    pub applied_rule: Option<PricingRuleInfo>,
}

/// Detailed price calculation result (includes all matched rules)
/// Use this for debugging, price management, and customer service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedPriceCalculationResult {
    /// Final calculated price after all modifiers
    pub final_price: rust_decimal::Decimal,

    /// Base price from product unit
    pub base_price: rust_decimal::Decimal,

    /// Tier price if applicable (based on quantity)
    pub tier_price: Option<rust_decimal::Decimal>,

    /// All matched pricing rules (sorted by priority DESC, created_at DESC)
    /// First rule in list is the winning rule
    pub all_matched_rules: Vec<DetailedPricingRuleInfo>,

    /// The winning rule that was applied (highest priority + newest)
    /// This is the same as all_matched_rules[0] if rules exist
    pub applied_rule: Option<PricingRuleInfo>,

    /// Number of rules that were overridden
    pub overridden_count: usize,

    /// Detailed calculation steps for debugging
    pub calculation_steps: Vec<String>,
}

/// Simplified pricing rule info (for standard results)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingRuleInfo {
    pub id: i64,
    pub name: String,
    pub priority: i32,
    pub modifier_type: ModifierType,
    pub modifier_value: rust_decimal::Decimal,
}

/// Detailed pricing rule info (for detailed results)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedPricingRuleInfo {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub priority: i32,
    pub target_type: TargetType,
    pub target_id: i64,
    pub scope: Scope,
    pub scope_id: Option<i64>,
    pub modifier_type: ModifierType,
    pub modifier_value: rust_decimal::Decimal,
    /// Indicates if this rule was actually applied (true for winning rule only)
    pub is_applied: bool,
    /// The price after applying this rule (only calculated for applied rule)
    pub result_price: Option<rust_decimal::Decimal>,
}
