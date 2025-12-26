use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub supplier_id: i64,
    pub name: String,
    pub sku: String,
    pub description: Option<String>,
    pub tax_rate: i32,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkCreateProductRequest {
    pub items: Vec<CreateProductRequest>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub supplier_id: Option<i64>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub tax_rate: Option<i32>,
    pub price: Option<Decimal>,
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ProductListRequest {
    pub page: Option<i64>,
    pub page_size: Option<i64>,
    pub search: Option<String>,
    pub search_key: Option<String>,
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
    pub description: Option<String>,
    pub tax_rate: i32,
    pub price: Decimal,
    pub stock_quantity: i32,
    pub category: Option<String>,
    pub is_active: bool,
}

impl From<crate::db::models::Product> for ProductResponse {
    fn from(product: crate::db::models::Product) -> Self {
        Self {
            id: product.id,
            supplier_id: product.supplier_id,
            name: product.name,
            sku: product.sku,
            description: product.description,
            tax_rate: product.tax_rate,
            price: product.price,
            stock_quantity: product.stock_quantity,
            category: product.category,
            is_active: product.is_active,
        }
    }
}
