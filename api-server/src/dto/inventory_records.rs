use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateInventoryRecordRequest {
    pub product_id: i64,
    pub product_unit_id: Option<i64>,
    pub record_type: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateInventoryRecordRequest {
    pub record_type: Option<String>,
    pub quantity: Option<i32>,
    pub unit_price: Option<Decimal>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InventoryRecordListRequest {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub search: Option<String>,
    pub search_key: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct PaginatedInventoryRecordResponse {
    pub items: Vec<InventoryRecordResponse>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize)]
pub struct InventoryRecordResponse {
    pub id: i64,
    pub sale_id: Option<i64>,
    pub product_id: i64,
    pub product_unit_id: Option<i64>,
    pub record_type: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub unit_name: String,
    pub base_quantity: i32,
    pub note: Option<String>,
    pub product_name: Option<String>,
    pub product_sku: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::db::models::InventoryRecord> for InventoryRecordResponse {
    fn from(record: crate::db::models::InventoryRecord) -> Self {
        Self {
            id: record.id,
            sale_id: record.sale_id,
            product_id: record.product_id,
            product_unit_id: record.product_unit_id,
            record_type: record.record_type,
            quantity: record.quantity,
            unit_price: record.unit_price,
            total_price: record.total_price,
            unit_name: record.unit_name,
            base_quantity: record.base_quantity,
            note: record.note,
            product_name: None,
            product_sku: None,
            created_at: record.created_at,
        }
    }
}

impl From<crate::db::models::InventoryRecordWithProduct> for InventoryRecordResponse {
    fn from(record: crate::db::models::InventoryRecordWithProduct) -> Self {
        Self {
            id: record.id,
            sale_id: record.sale_id,
            product_id: record.product_id,
            product_unit_id: record.product_unit_id,
            record_type: record.record_type,
            quantity: record.quantity,
            unit_price: record.unit_price,
            total_price: record.total_price,
            unit_name: record.unit_name,
            base_quantity: record.base_quantity,
            note: record.note,
            product_name: Some(record.product_name),
            product_sku: Some(record.product_sku),
            created_at: record.created_at,
        }
    }
}
