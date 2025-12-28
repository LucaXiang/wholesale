use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub supplier_id: i64,
    pub name: String,
    pub sku: String,
    pub product_id: i64,
    pub barcode: Option<String>,
    pub description: Option<String>,
    pub tax_rate: i32,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category_id: i64,
    pub sub_category: Option<String>,
    pub base_unit: String,
    pub name_es: Option<String>,
    #[serde(default)]
    pub cost_price: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct BulkCreateProductRequest {
    pub items: Vec<CreateProductRequest>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub supplier_id: Option<i64>,
    pub name: Option<String>,
    pub product_id: Option<i64>,
    pub barcode: Option<String>,
    pub description: Option<String>,
    pub tax_rate: Option<i32>,
    pub price: Option<Decimal>,
    pub category_id: Option<i64>,
    pub sub_category: Option<String>,
    pub base_unit: Option<String>,
    pub name_es: Option<String>,
    pub cost_price: Option<Decimal>,
}

#[derive(Debug, Deserialize)]
pub struct ProductListRequest {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub search: Option<String>,
    pub search_key: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<i32>, // 1 for asc, -1 for desc
}

#[derive(Debug, Serialize)]
pub struct PaginatedProductResponse {
    pub items: Vec<ProductResponse>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

#[derive(Debug, Deserialize)]
pub struct DeleteProductsRequest {
    pub ids: Vec<i64>,
}

#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id: i64,
    pub supplier_id: i64,
    pub name: String,
    pub sku: String,
    pub product_id: i64,
    pub barcode: Option<String>,
    pub description: Option<String>,
    pub tax_rate: i32,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category_id: i64,
    pub sub_category: Option<String>,
    pub base_unit: String,
    pub name_es: Option<String>,
    pub cost_price: Decimal,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::db::models::Product> for ProductResponse {
    fn from(product: crate::db::models::Product) -> Self {
        Self {
            id: product.id,
            supplier_id: product.supplier_id,
            name: product.name,
            sku: product.sku,
            product_id: product.product_id,
            barcode: product.barcode,
            description: product.description,
            tax_rate: product.tax_rate,
            price: product.price,
            stock_quantity: product.stock_quantity,
            category_id: product.category_id,
            sub_category: product.sub_category,
            base_unit: product.base_unit,
            name_es: product.name_es,
            cost_price: product.cost_price,
            is_active: product.is_active,
            created_at: product.created_at,
            updated_at: product.updated_at,
        }
    }
}

/// Product response with related entity names (for optimized queries)
#[derive(Debug, Serialize)]
pub struct ProductWithRelationsResponse {
    pub id: i64,
    pub supplier_id: i64,
    pub name: String,
    pub sku: String,
    pub product_id: i64,
    pub barcode: Option<String>,
    pub description: Option<String>,
    pub tax_rate: i32,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category_id: i64,
    pub sub_category: Option<String>,
    pub base_unit: String,
    pub name_es: Option<String>,
    pub cost_price: Decimal,
    pub is_active: bool,
    pub supplier_name: String,
    pub category_name: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::db::models::ProductWithRelations> for ProductWithRelationsResponse {
    fn from(product: crate::db::models::ProductWithRelations) -> Self {
        Self {
            id: product.id,
            supplier_id: product.supplier_id,
            name: product.name,
            sku: product.sku,
            product_id: product.product_id,
            barcode: product.barcode,
            description: product.description,
            tax_rate: product.tax_rate,
            price: product.price,
            stock_quantity: product.stock_quantity,
            category_id: product.category_id,
            sub_category: product.sub_category,
            base_unit: product.base_unit,
            name_es: product.name_es,
            cost_price: product.cost_price,
            is_active: product.is_active,
            supplier_name: product.supplier_name,
            category_name: product.category_name,
            created_at: product.created_at,
            updated_at: product.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PaginatedProductWithRelationsResponse {
    pub items: Vec<ProductWithRelationsResponse>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}
