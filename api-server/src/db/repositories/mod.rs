pub mod categories;
pub mod customers;
pub mod inventory_records;
pub mod products;
pub mod suppliers;
pub mod users;

pub use categories::{CategoryCreateArgs, CategoryUpdateArgs};
pub use customers::{CustomerCreateArgs, CustomerRepository, CustomerUpdateArgs};
pub use inventory_records::{
    InventoryRecordCreateArgs, InventoryRecordRepository, InventoryRecordUpdateArgs,
};
pub use products::{ProductCreateArgs, ProductRepository, ProductUpdateArgs};
pub use suppliers::{SupplierCreateArgs, SupplierRepository, SupplierUpdateArgs};
pub use users::UserRepository;
