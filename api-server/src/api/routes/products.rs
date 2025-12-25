use crate::api::error::ApiError;
use crate::db::repositories::products::{ProductCreateArgs, ProductUpdateArgs};
use crate::db::repositories::ProductRepository;
use crate::dto::{CreateProductRequest, ProductResponse, UpdateProductRequest};
use axum::{
    extract::{Path, State},
    Json,
};
use sqlx::PgPool;

/// GET /api/products - Get all products
pub async fn list_products(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<ProductResponse>>, ApiError> {
    let products = ProductRepository::find_all(&pool).await?;
    let responses: Vec<ProductResponse> = products.into_iter().map(Into::into).collect();
    Ok(Json(responses))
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
    if ![0, 4, 10, 21].contains(&payload.tax_rate) {
        return Err(ApiError::BadRequest(
            "Tax rate must be 0, 4, 10, or 21".to_string(),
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
        category: payload.category.as_deref(),
    };

    let product = ProductRepository::create(&pool, args).await?;

    Ok(Json(product.into()))
}

/// PUT /api/products/:id - Update product (partial update)
pub async fn update_product(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, ApiError> {
    // Validate tax rate if provided
    if let Some(tax_rate) = payload.tax_rate {
        if ![0, 4, 10, 21].contains(&tax_rate) {
            return Err(ApiError::BadRequest(
                "Tax rate must be 0, 4, 10, or 21".to_string(),
            ));
        }
    }

    let args = ProductUpdateArgs {
        supplier_id: payload.supplier_id,
        name: payload.name.as_deref(),
        description: payload.description.as_deref(),
        tax_rate: payload.tax_rate,
        price: payload.price,
        category: payload.category.as_deref(),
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
