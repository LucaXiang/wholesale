use crate::api::error::ApiError;
use crate::api::middleware::auth::check_permission;
use crate::db::repositories::ProductRepository;
use crate::db::repositories::products::{ProductCreateArgs, ProductUpdateArgs};
use crate::dto::{
    BulkCreateProductRequest, Claims, CreateProductRequest, DeleteProductsRequest,
    PaginatedProductWithRelationsResponse, ProductListRequest, ProductResponse,
    ProductWithRelationsResponse, UpdateProductRequest,
};
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
};
use sqlx::PgPool;

/// GET /api/products - Get all products with pagination and search (optimized with JOIN)
pub async fn list_products(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(query): Query<ProductListRequest>,
) -> Result<Json<PaginatedProductWithRelationsResponse>, ApiError> {
    check_permission(&claims, "products:read")?;

    let (page, page_size) = super::pagination(query.page, query.page_size, 10)?;

    // Use optimized query with JOIN to get supplier and category names
    let (products, total) = ProductRepository::find_with_filter_and_relations(
        &pool,
        page,
        page_size,
        query.search,
        query.search_key,
        query.sort_by,
        query.sort_order,
    )
    .await?;

    let items: Vec<ProductWithRelationsResponse> = products.into_iter().map(Into::into).collect();
    let total_pages = (total + page_size - 1) / page_size;

    Ok(Json(PaginatedProductWithRelationsResponse {
        items,
        total,
        page,
        page_size,
        total_pages,
    }))
}

/// GET /api/products/:id - Get product by ID
pub async fn get_product(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<ProductResponse>, ApiError> {
    check_permission(&claims, "products:read")?;

    let product = ProductRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Product {} not found", id)))?;
    Ok(Json(product.into()))
}

/// POST /api/products - Create new product
pub async fn create_product(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<CreateProductRequest>,
) -> Result<Json<ProductResponse>, ApiError> {
    check_permission(&claims, "products:create")?;

    // Validate tax rate
    if payload.tax_rate < 0 || payload.tax_rate > 100 {
        return Err(ApiError::BadRequest(
            "Tax rate must be between 0 and 100".to_string(),
        ));
    }

    // Check if SKU already exists
    if ProductRepository::find_by_sku(&pool, &payload.sku)
        .await?
        .is_some()
    {
        return Err(ApiError::BadRequest(format!(
            "Product with SKU {} already exists",
            payload.sku
        )));
    }

    let args = ProductCreateArgs {
        supplier_id: payload.supplier_id,
        name: &payload.name,
        sku: &payload.sku,
        description: payload.description.as_deref(),
        tax_rate: payload.tax_rate,
        price: payload.price,
        stock_quantity: payload.stock_quantity,
        category_id: payload.category_id,
        sub_category: payload.sub_category.as_deref(),
        product_id: payload.product_id,
        barcode: payload.barcode.as_deref().filter(|v| !v.is_empty()),
        base_unit: &payload.base_unit,
        name_es: payload.name_es.as_deref(),
        cost_price: payload.cost_price,
    };

    let product = ProductRepository::create(&pool, args).await?;

    Ok(Json(product.into()))
}

/// POST /api/products/bulk - Create products in bulk
pub async fn create_products_bulk(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<BulkCreateProductRequest>,
) -> Result<Json<Vec<ProductResponse>>, ApiError> {
    check_permission(&claims, "products:create")?;

    if payload.items.is_empty() {
        return Ok(Json(vec![]));
    }

    // Collect all SKUs and barcodes for batch validation
    let skus: Vec<String> = payload.items.iter().map(|i| i.sku.clone()).collect();
    let barcodes: Vec<String> = payload
        .items
        .iter()
        .filter_map(|i| i.barcode.clone())
        .collect();

    // Batch check for existing SKUs (optimized: 1 query instead of N queries)
    let existing_skus = ProductRepository::find_by_skus(&pool, &skus).await?;
    if !existing_skus.is_empty() {
        let duplicate_skus: Vec<String> = existing_skus.iter().map(|p| p.sku.clone()).collect();
        return Err(ApiError::Conflict(format!(
            "The following SKUs already exist: {}",
            duplicate_skus.join(", ")
        )));
    }

    // Batch check for existing barcodes (optimized: 1 query instead of N queries)
    if !barcodes.is_empty() {
        let existing_barcodes = ProductRepository::find_by_barcodes(&pool, &barcodes).await?;
        if !existing_barcodes.is_empty() {
            let duplicate_barcodes: Vec<String> = existing_barcodes
                .iter()
                .filter_map(|p| p.barcode.clone())
                .collect();
            return Err(ApiError::Conflict(format!(
                "The following barcodes already exist: {}",
                duplicate_barcodes.join(", ")
            )));
        }
    }

    // Validate and prepare args
    let mut args_list = Vec::with_capacity(payload.items.len());

    for item in &payload.items {
        // Basic validation
        if item.tax_rate < 0 || item.tax_rate > 100 {
            return Err(ApiError::BadRequest(format!(
                "Tax rate must be between 0 and 100. SKU: {}",
                item.sku
            )));
        }

        args_list.push(ProductCreateArgs {
            supplier_id: item.supplier_id,
            name: &item.name,
            sku: &item.sku,
            description: item.description.as_deref(),
            tax_rate: item.tax_rate,
            price: item.price,
            stock_quantity: item.stock_quantity,
            category_id: item.category_id,
            sub_category: item.sub_category.as_deref(),
            product_id: item.product_id,
            barcode: item.barcode.as_deref().filter(|v| !v.is_empty()),
            base_unit: &item.base_unit,
            name_es: item.name_es.as_deref(),
            cost_price: item.cost_price,
        });
    }

    // Create all products in bulk
    let products = ProductRepository::create_bulk(&pool, args_list).await?;

    let responses: Vec<ProductResponse> = products.into_iter().map(Into::into).collect();

    Ok(Json(responses))
}

/// PUT /api/products/:id - Update product (partial update)
pub async fn update_product(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, ApiError> {
    check_permission(&claims, "products:update")?;

    // Validate tax rate if provided
    if let Some(tax_rate) = payload.tax_rate
        && !(0..=100).contains(&tax_rate)
    {
        return Err(ApiError::BadRequest(
            "Tax rate must be between 0 and 100".to_string(),
        ));
    }

    let args = ProductUpdateArgs {
        supplier_id: payload.supplier_id,
        name: payload.name.as_deref(),
        description: payload.description.as_deref(),
        tax_rate: payload.tax_rate,
        price: payload.price,
        category_id: payload.category_id,
        sub_category: payload.sub_category.as_deref(),
        product_id: payload.product_id,
        barcode: payload.barcode.as_deref().filter(|v| !v.is_empty()),
        base_unit: payload.base_unit.as_deref(),
        name_es: payload.name_es.as_deref(),
        cost_price: payload.cost_price,
    };

    // Update product using COALESCE in repository
    let product = ProductRepository::update(&pool, id, args)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => ApiError::NotFound(format!("Product {} not found", id)),
            _ => ApiError::from(e),
        })?;

    Ok(Json(product.into()))
}

/// DELETE /api/products/:id - Delete product (soft delete)
pub async fn delete_product(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "products:delete")?;

    ProductRepository::delete(&pool, id).await?;
    Ok(Json(()))
}

/// DELETE /api/products - Bulk delete products (soft delete)
pub async fn delete_products_bulk(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(payload): Json<DeleteProductsRequest>,
) -> Result<Json<()>, ApiError> {
    check_permission(&claims, "products:delete")?;

    if payload.ids.is_empty() {
        return Ok(Json(()));
    }

    ProductRepository::delete_bulk(&pool, &payload.ids).await?;
    Ok(Json(()))
}
