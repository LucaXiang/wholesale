use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateInventoryRecordRequest {
    pub product_id: i64,
    pub record_type: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateInventoryRecordRequest {
    pub record_type: Option<String>,
    pub quantity: Option<i32>,
    pub unit_price: Option<Decimal>,
    pub total_price: Option<Decimal>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InventoryRecordResponse {
    pub id: i64,
    pub product_id: i64,
    pub record_type: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub note: Option<String>,
}

impl From<crate::db::models::InventoryRecord> for InventoryRecordResponse {
    fn from(record: crate::db::models::InventoryRecord) -> Self {
        Self {
            id: record.id,
            product_id: record.product_id,
            record_type: record.record_type,
            quantity: record.quantity,
            unit_price: record.unit_price,
            total_price: record.total_price,
            note: record.note,
        }
    }
}
