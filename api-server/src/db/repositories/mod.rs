pub mod categories;
pub mod customers;
pub mod inventory_records;
pub mod macros;
pub mod product_unit_tags;
pub mod product_units;
pub mod products;
pub mod suppliers;
pub mod tags;
pub mod traits;
pub mod users;

pub use categories::{CategoryCreateArgs, CategoryRepository, CategoryUpdateArgs};
pub use customers::{CustomerCreateArgs, CustomerRepository, CustomerUpdateArgs};
pub use inventory_records::{
    InventoryRecordCreateArgs, InventoryRecordRepository, InventoryRecordUpdateArgs,
};
pub use product_unit_tags::ProductUnitTagRepository;
pub use product_units::{ProductUnitCreateArgs, ProductUnitRepository, ProductUnitUpdateArgs};
pub use products::{ProductCreateArgs, ProductRepository, ProductUpdateArgs};
pub use suppliers::{SupplierCreateArgs, SupplierRepository, SupplierUpdateArgs};
pub use tags::{TagCreateArgs, TagRepository, TagUpdateArgs};
pub use traits::SearchableRepository;
pub use users::UserRepository;
