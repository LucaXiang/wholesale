pub mod auth;
pub mod categories;
pub mod customer_groups;
pub mod customers;
pub mod health;
pub mod inventory_records;
pub mod price_calculation;
pub mod pricing_rules;
pub mod product_unit_tags;
pub mod product_units;
pub mod products;
pub mod retail;
pub mod suppliers;
pub mod tags;
pub mod tier_prices;
pub mod users;

pub use auth::{login, logout, me};
pub use customer_groups::{
    bulk_create_customer_groups, bulk_delete_customer_groups, create_customer_group,
    delete_customer_group, get_customer_group, get_customer_group_ancestors,
    get_customer_group_descendants, list_customer_groups, list_customer_groups_with_hierarchy,
    update_customer_group,
};
pub use customers::{
    create_customer, create_customers_bulk, delete_customer, delete_customers_bulk, get_customer,
    list_customers, update_customer,
};
pub use health::health;
pub use inventory_records::{
    create_inventory_record, delete_inventory_record, get_inventory_record,
    get_inventory_records_by_product, list_inventory_records, update_inventory_record,
};
pub use price_calculation::{calculate_batch_prices, calculate_price, calculate_price_detailed};
pub use pricing_rules::{
    bulk_create_pricing_rules, bulk_delete_pricing_rules, create_pricing_rule, delete_pricing_rule,
    get_pricing_rule, list_pricing_rules, update_pricing_rule,
};
pub use product_unit_tags::{
    add_product_unit_tag, get_product_unit_tags, remove_product_unit_tag, set_product_unit_tags,
};
pub use product_units::{
    batch_create_product_units, create_product_unit, delete_product_unit, get_default_product_unit,
    get_product_unit, get_product_unit_by_barcode, list_product_units, update_product_unit,
};
pub use products::{
    create_product, create_products_bulk, delete_product, delete_products_bulk, get_product,
    list_products, update_product,
};
pub use suppliers::{
    bulk_create_suppliers, bulk_delete_suppliers, create_supplier, delete_supplier, get_supplier,
    list_suppliers, update_supplier,
};
pub use tags::{
    bulk_create_tags, bulk_delete_tags, create_tag, delete_tag, get_tag, list_tags,
    list_tags_with_usage, update_tag,
};
pub use tier_prices::{
    batch_create_tier_prices, bulk_delete_tier_prices, create_tier_price, delete_tier_price,
    get_tier_price, list_tier_prices, update_tier_price,
};

fn pagination(
    page: Option<i64>,
    size: Option<i64>,
    default_size: i64,
) -> Result<(i64, i64), super::error::ApiError> {
    let (page, size) = (page.unwrap_or(1), size.unwrap_or(default_size));
    if !(1..=1_000_000_000).contains(&page) || !(1..=1000).contains(&size) {
        return Err(super::error::ApiError::BadRequest(
            "页码或每页数量超出范围".into(),
        ));
    }
    Ok((page, size))
}
pub mod workspace;
