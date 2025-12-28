pub mod auth;
pub mod categories;
pub mod customers;
pub mod inventory_records;
pub mod pricing;
pub mod product_units;
pub mod products;
pub mod suppliers;
pub mod tags;
pub mod users;

pub use auth::{Claims, LoginRequest, LoginResponse, UserInfo};
pub use categories::{CategoryResponse, CreateCategoryRequest, UpdateCategoryRequest};
pub use customers::{
    CreateCustomerRequest, CustomerListRequest, CustomerResponse, PaginatedCustomerResponse,
    UpdateCustomerRequest,
};
pub use inventory_records::{
    CreateInventoryRecordRequest, InventoryRecordListRequest, InventoryRecordResponse,
    PaginatedInventoryRecordResponse, UpdateInventoryRecordRequest,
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
pub use tags::{
    CreateTagRequest, SetProductUnitTagsRequest, TagResponse, TagWithUsageResponse,
    UpdateTagRequest,
};
pub use users::{CreateUserRequest, DeleteUsersRequest, UpdateUserRequest, UserResponse};
pub use pricing::{
    BatchCalculatePriceRequest, BatchPriceCalculationResponse, CalculatePriceRequest,
    CartItem, CreateCustomerGroupRequest, CreatePricingRuleRequest, CreateTierPriceRequest,
    CustomerGroupResponse, DetailedPriceCalculationResponse, DetailedPricingRuleInfoResponse,
    PriceCalculationResponse, PricingRuleInfoResponse, PricingRuleResponse, TierPriceResponse,
    UpdateCustomerGroupRequest, UpdatePricingRuleRequest, UpdateTierPriceRequest,
    BatchCreateTierPricesRequest, TierPriceInput,
};
