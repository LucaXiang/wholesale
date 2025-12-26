pub mod auth;
pub mod suppliers;
pub mod customers;
pub mod products;
pub mod inventory_records;
pub mod categories;

pub use auth::{Claims, LoginRequest, LoginResponse, UserInfo};
pub use suppliers::{
    BulkCreateSupplierRequest, CreateSupplierRequest, DeleteSuppliersRequest,
    PaginatedSupplierResponse, SupplierListRequest, SupplierResponse, UpdateSupplierRequest,
};
pub use customers::{CreateCustomerRequest, CustomerResponse, UpdateCustomerRequest};
pub use products::{
    BulkCreateProductRequest, CreateProductRequest, DeleteProductsRequest,
    PaginatedProductResponse, PaginatedProductWithRelationsResponse, ProductListRequest,
    ProductResponse, ProductWithRelationsResponse, UpdateProductRequest,
};
pub use inventory_records::{
    CreateInventoryRecordRequest, InventoryRecordResponse, UpdateInventoryRecordRequest,
};
pub use categories::{CreateCategoryRequest, UpdateCategoryRequest, CategoryResponse};
