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
    pub barcode: Option<String>,  // Changed to Option (barcode moved to product_units)
    pub description: Option<String>,
    pub tax_rate: i32,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub price: rust_decimal::Decimal,
    pub stock_quantity: i32,
    pub category_id: i64,
    pub sub_category: Option<String>,
    pub base_unit: String,  // New: base unit (e.g., "个", "kg")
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
    pub record_type: String,
    pub quantity: i32,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub unit_price: rust_decimal::Decimal,
    #[sqlx(try_from = "sqlx::types::Decimal")]
    pub total_price: rust_decimal::Decimal,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
