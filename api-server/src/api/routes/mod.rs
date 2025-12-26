pub mod auth;
pub mod categories;
pub mod customers;
pub mod health;
pub mod inventory_records;
pub mod products;
pub mod suppliers;

pub use auth::{login, logout, me};
pub use customers::{
    create_customer, delete_customer, get_customer, list_customers, update_customer,
};
pub use health::health;
pub use inventory_records::{
    create_inventory_record, delete_inventory_record, get_inventory_record,
    get_inventory_records_by_product, list_inventory_records, update_inventory_record,
};
pub use products::{
    create_product, create_products_bulk, delete_product, delete_products_bulk, get_product,
    list_products, update_product,
};
pub use suppliers::{
    bulk_create_suppliers, bulk_delete_suppliers, create_supplier, delete_supplier, get_supplier,
    list_suppliers, update_supplier,
};
