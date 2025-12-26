use crate::api::error::ApiError;
use crate::db::repositories::products::{ProductCreateArgs, ProductUpdateArgs};
use crate::db::repositories::ProductRepository;
use crate::dto::{
    BulkCreateProductRequest, CreateProductRequest, DeleteProductsRequest,
    PaginatedProductResponse, ProductListRequest, ProductResponse, UpdateProductRequest,
};
use axum::{
    extract::{Path, Query, State},
    Json,
};
use sqlx::PgPool;

/// GET /api/products - Get all products with pagination and search
pub async fn list_products(
    State(pool): State<PgPool>,
    Query(query): Query<ProductListRequest>,
) -> Result<Json<PaginatedProductResponse>, ApiError> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);

    let (products, total) =
        ProductRepository::find_with_filter(&pool, page, page_size, query.search, query.search_key)
            .await?;

    let items: Vec<ProductResponse> = products.into_iter().map(Into::into).collect();
    let total_pages = (total as f64 / page_size as f64).ceil() as i64;

    Ok(Json(PaginatedProductResponse {
        items,
        total,
        page,
        page_size,
        total_pages,
    }))
}

/// GET /api/products/:id - Get product by ID
pub async fn get_product(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<ProductResponse>, ApiError> {
    let product = ProductRepository::find_by_id(&pool, id)
        .await?
        .ok_or(ApiError::NotFound(format!("Product {} not found", id)))?;
    Ok(Json(product.into()))
}

/// POST /api/products - Create new product
pub async fn create_product(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateProductRequest>,
) -> Result<Json<ProductResponse>, ApiError> {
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
        barcode: &payload.barcode,
    };

    let product = ProductRepository::create(&pool, args).await?;

    Ok(Json(product.into()))
}

/// POST /api/products/bulk - Create products in bulk
pub async fn create_products_bulk(
    State(pool): State<PgPool>,
    Json(payload): Json<BulkCreateProductRequest>,
) -> Result<Json<Vec<ProductResponse>>, ApiError> {
    if payload.items.is_empty() {
        return Ok(Json(vec![]));
    }

    // Prepare args
    let mut args_list = Vec::with_capacity(payload.items.len());

    for item in &payload.items {
        // Basic validation
        if item.tax_rate < 0 || item.tax_rate > 100 {
            return Err(ApiError::BadRequest(format!(
                "Tax rate must be between 0 and 100. SKU: {}",
                item.sku
            )));
        }

        // Note: In a real bulk insert, we might want to check all SKUs first or handle conflicts gracefully
        // For now, we'll let the DB constraint fail if there's a duplicate (though find_by_sku check above suggests we want manual check)
        // Optimization: checking one by one is slow. We should check all SKUs in one query.
        // But to keep it simple and consistent with the repository pattern, we'll proceed.
        // Actually, the repository create_bulk will likely fail if a unique constraint is violated.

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
            barcode: &item.barcode,
        });
    }

    // Check for existing SKUs to provide better error message
    // This is optional but good for UX. Skipping for now to rely on DB constraints or simplicity.

    let products = ProductRepository::create_bulk(&pool, args_list).await?;
    let responses: Vec<ProductResponse> = products.into_iter().map(Into::into).collect();

    Ok(Json(responses))
}

/// PUT /api/products/:id - Update product (partial update)
pub async fn update_product(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, ApiError> {
    // Validate tax rate if provided
    if let Some(tax_rate) = payload.tax_rate {
        if !(0..=100).contains(&tax_rate) {
            return Err(ApiError::BadRequest(
                "Tax rate must be between 0 and 100".to_string(),
            ));
        }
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
        barcode: payload.barcode.as_deref(),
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
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<()>, ApiError> {
    ProductRepository::delete(&pool, id).await?;
    Ok(Json(()))
}

/// DELETE /api/products - Bulk delete products (soft delete)
pub async fn delete_products_bulk(
    State(pool): State<PgPool>,
    Json(payload): Json<DeleteProductsRequest>,
) -> Result<Json<()>, ApiError> {
    if payload.ids.is_empty() {
        return Ok(Json(()));
    }

    ProductRepository::delete_bulk(&pool, payload.ids).await?;
    Ok(Json(()))
}
