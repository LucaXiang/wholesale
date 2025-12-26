pub mod auth;
pub mod categories;
pub mod customers;
pub mod inventory_records;
pub mod product_units;
pub mod products;
pub mod suppliers;
pub mod users;

pub use auth::{Claims, LoginRequest, LoginResponse, UserInfo};
pub use categories::{CategoryResponse, CreateCategoryRequest, UpdateCategoryRequest};
pub use customers::{
    CreateCustomerRequest, CustomerListRequest, CustomerResponse, PaginatedCustomerResponse,
    UpdateCustomerRequest,
};
pub use inventory_records::{
    CreateInventoryRecordRequest, InventoryRecordResponse, UpdateInventoryRecordRequest,
};
pub use product_units::{
    CreateProductUnitRequest, ProductUnitResponse, UpdateProductUnitRequest,
};
pub use products::{
    BulkCreateProductRequest, CreateProductRequest, DeleteProductsRequest,
    PaginatedProductResponse, PaginatedProductWithRelationsResponse, ProductListRequest,
    ProductResponse, ProductWithRelationsResponse, UpdateProductRequest,
};
pub use suppliers::{
    BulkCreateSupplierRequest, CreateSupplierRequest, DeleteSuppliersRequest,
    PaginatedSupplierResponse, SupplierListRequest, SupplierResponse, UpdateSupplierRequest,
};
pub use users::{CreateUserRequest, DeleteUsersRequest, UpdateUserRequest, UserResponse};
