pub mod auth;
pub mod categories;
pub mod customers;
pub mod health;
pub mod inventory_records;
pub mod product_units;
pub mod products;
pub mod suppliers;
pub mod users;

pub use auth::{login, logout, me};
pub use customers::{
    create_customer, create_customers_bulk, delete_customer, delete_customers_bulk, get_customer,
    list_customers, update_customer,
};
pub use health::health;
pub use inventory_records::{
    create_inventory_record, delete_inventory_record, get_inventory_record,
    get_inventory_records_by_product, list_inventory_records, update_inventory_record,
};
pub use product_units::{
    batch_create_product_units, create_product_unit, delete_product_unit,
    get_default_product_unit, get_product_unit, get_product_unit_by_barcode,
    list_product_units, update_product_unit,
};
pub use products::{
    create_product, create_products_bulk, delete_product, delete_products_bulk, get_product,
    list_products, update_product,
};
pub use suppliers::{
    bulk_create_suppliers, bulk_delete_suppliers, create_supplier, delete_supplier, get_supplier,
    list_suppliers, update_supplier,
};
