pub mod error;
pub mod middleware;
pub mod routes;

use axum::{
    Router,
    extract::FromRef,
    middleware as axum_middleware,
    routing::{get, post},
};
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::trace::TraceLayer;

use crate::services::AuthService;

#[derive(Clone, FromRef)]
pub struct AppState {
    pub pool: PgPool,
    pub auth_service: Arc<AuthService>,
}

/// Create the main router with all routes
pub fn create_router(
    pool: PgPool,
    auth_service: Arc<AuthService>,
    origins: Option<&str>,
) -> Router {
    let state = AppState {
        pool,
        auth_service: auth_service.clone(),
    };

    // Public routes (no authentication required)
    let public_routes: Router<AppState> = Router::new()
        .route("/auth/login", post(routes::login))
        .route("/health", get(routes::health));

    // Protected routes (authentication required)
    let protected_routes: Router<AppState> = Router::new()
        .route("/auth/me", get(routes::me))
        .route("/retail/catalog", get(routes::retail::catalog))
        .route(
            "/sales",
            get(routes::retail::list).post(routes::retail::checkout),
        )
        .route("/sales/summary", get(routes::retail::summary))
        .route("/sales/{id}/refund", post(routes::retail::refund))
        .route("/overview", get(routes::workspace::overview))
        .route(
            "/orders",
            get(routes::workspace::list).post(routes::workspace::create),
        )
        .route(
            "/orders/{id}",
            axum::routing::delete(routes::workspace::remove),
        )
        .route("/auth/logout", post(routes::logout))
        // Categories
        .route(
            "/categories/bulk",
            post(routes::categories::bulk_create_categories),
        )
        .route(
            "/categories",
            get(routes::categories::list_categories)
                .post(routes::categories::create_category)
                .delete(routes::categories::bulk_delete_categories),
        )
        .route(
            "/categories/{id}",
            get(routes::categories::get_category)
                .put(routes::categories::update_category)
                .delete(routes::categories::delete_category),
        )
        // Suppliers
        .route("/suppliers/bulk", post(routes::bulk_create_suppliers))
        .route(
            "/suppliers",
            get(routes::list_suppliers)
                .post(routes::create_supplier)
                .delete(routes::bulk_delete_suppliers),
        )
        .route(
            "/suppliers/{id}",
            get(routes::get_supplier)
                .put(routes::update_supplier)
                .delete(routes::delete_supplier),
        )
        // Customers
        .route("/customers/bulk", post(routes::create_customers_bulk))
        .route(
            "/customers",
            get(routes::list_customers)
                .post(routes::create_customer)
                .delete(routes::delete_customers_bulk),
        )
        .route(
            "/customers/{id}",
            get(routes::get_customer)
                .put(routes::update_customer)
                .delete(routes::delete_customer),
        )
        // Products
        .route("/products/bulk", post(routes::create_products_bulk))
        .route(
            "/products",
            get(routes::list_products)
                .post(routes::create_product)
                .delete(routes::delete_products_bulk),
        )
        .route(
            "/products/{id}",
            get(routes::get_product)
                .put(routes::update_product)
                .delete(routes::delete_product),
        )
        // Product Units
        .route(
            "/product-units/batch",
            post(routes::batch_create_product_units),
        )
        .route(
            "/product-units/product/{product_id}",
            get(routes::list_product_units),
        )
        .route(
            "/product-units/product/{product_id}/default",
            get(routes::get_default_product_unit),
        )
        .route(
            "/product-units/barcode/{barcode}",
            get(routes::get_product_unit_by_barcode),
        )
        .route(
            "/product-units/{id}",
            get(routes::get_product_unit)
                .put(routes::update_product_unit)
                .delete(routes::delete_product_unit),
        )
        .route("/product-units", post(routes::create_product_unit))
        // Tags management
        .route("/tags/bulk", post(routes::bulk_create_tags))
        .route("/tags/with-usage", get(routes::list_tags_with_usage))
        .route(
            "/tags",
            get(routes::list_tags)
                .post(routes::create_tag)
                .delete(routes::bulk_delete_tags),
        )
        .route(
            "/tags/{id}",
            get(routes::get_tag)
                .put(routes::update_tag)
                .delete(routes::delete_tag),
        )
        // Product unit tags
        .route(
            "/product-units/{id}/tags",
            get(routes::get_product_unit_tags).put(routes::set_product_unit_tags),
        )
        .route(
            "/product-units/{id}/tags/{tag_id}",
            post(routes::add_product_unit_tag).delete(routes::remove_product_unit_tag),
        )
        // Inventory Records
        .route(
            "/inventory-records",
            get(routes::list_inventory_records).post(routes::create_inventory_record),
        )
        .route(
            "/inventory-records/product/{product_id}",
            get(routes::get_inventory_records_by_product),
        )
        .route(
            "/inventory-records/{id}",
            get(routes::get_inventory_record)
                .put(routes::update_inventory_record)
                .delete(routes::delete_inventory_record),
        )
        // Customer Groups
        .route(
            "/customer-groups/hierarchy",
            get(routes::list_customer_groups_with_hierarchy),
        )
        .route(
            "/customer-groups/bulk",
            post(routes::bulk_create_customer_groups),
        )
        .route(
            "/customer-groups",
            get(routes::list_customer_groups)
                .post(routes::create_customer_group)
                .delete(routes::bulk_delete_customer_groups),
        )
        .route(
            "/customer-groups/{id}/ancestors",
            get(routes::get_customer_group_ancestors),
        )
        .route(
            "/customer-groups/{id}/descendants",
            get(routes::get_customer_group_descendants),
        )
        .route(
            "/customer-groups/{id}",
            get(routes::get_customer_group)
                .put(routes::update_customer_group)
                .delete(routes::delete_customer_group),
        )
        // Tier Prices
        .route("/tier-prices/batch", post(routes::batch_create_tier_prices))
        .route(
            "/tier-prices",
            get(routes::list_tier_prices)
                .post(routes::create_tier_price)
                .delete(routes::bulk_delete_tier_prices),
        )
        .route(
            "/tier-prices/{id}",
            get(routes::get_tier_price)
                .put(routes::update_tier_price)
                .delete(routes::delete_tier_price),
        )
        // Pricing Rules
        .route(
            "/pricing-rules/bulk",
            post(routes::bulk_create_pricing_rules),
        )
        .route(
            "/pricing-rules",
            get(routes::list_pricing_rules)
                .post(routes::create_pricing_rule)
                .delete(routes::bulk_delete_pricing_rules),
        )
        .route(
            "/pricing-rules/{id}",
            get(routes::get_pricing_rule)
                .put(routes::update_pricing_rule)
                .delete(routes::delete_pricing_rule),
        )
        // Price Calculation
        .route("/pricing/calculate", post(routes::calculate_price))
        .route(
            "/pricing/calculate-detailed",
            post(routes::calculate_price_detailed),
        )
        .route(
            "/pricing/calculate-batch",
            post(routes::calculate_batch_prices),
        )
        // Users (Admin only)
        .nest(
            "/users",
            routes::users::router()
                .layer(axum_middleware::from_fn(middleware::auth::require_admin)),
        )
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::auth_middleware,
        ));

    // Combine routes
    Router::new()
        .nest("/api", public_routes.merge(protected_routes))
        // Logging middleware (request ID and logging)
        .layer(axum_middleware::from_fn(middleware::request_id_middleware))
        .layer(axum_middleware::from_fn(
            middleware::request_logging_middleware,
        ))
        // CORS layer
        .layer(middleware::cors_layer(origins))
        // Tower HTTP trace layer
        .layer(tower_http::compression::CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
