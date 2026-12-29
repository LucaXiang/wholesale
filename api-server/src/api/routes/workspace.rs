use crate::{
    api::{error::ApiError, middleware::auth::check_permission},
    dto::Claims,
    services::pricing::PricingEngine,
};
use axum::{
    Extension, Json,
    extract::{Path, State},
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Serialize, sqlx::FromRow)]
pub struct StockGroup {
    category: String,
    products: i64,
    unavailable: i64,
    value: Decimal,
}

// Use cost, never retail prices. Grouping by category avoids adding incompatible units.
pub async fn overview(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<StockGroup>>, ApiError> {
    check_permission(&claims, "products:read")?;
    Ok(Json(
        sqlx::query_as(
            "SELECT c.name AS category, COUNT(*) AS products,
        COUNT(*) FILTER (WHERE p.stock_quantity=0) AS unavailable,
        SUM(p.stock_quantity * p.cost_price) AS value
        FROM products p JOIN categories c ON p.category_id=c.id
        WHERE p.is_active GROUP BY c.id ORDER BY value DESC, c.id",
        )
        .fetch_all(&pool)
        .await?,
    ))
}

#[derive(Deserialize)]
pub struct DraftRequest {
    customer_id: Option<i64>,
    lines: Vec<Line>,
}

#[derive(Deserialize)]
struct Line {
    product_unit_id: i64,
    quantity: i32,
    expected_price: Decimal,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Draft {
    customer_id: Option<i64>,
    id: i64,
    customer_name: String,
    created_at: chrono::DateTime<chrono::Utc>,
    lines: serde_json::Value,
    total: Decimal,
}

pub async fn list(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Draft>>, ApiError> {
    check_permission(&claims, "orders:read")?;
    Ok(Json(
        sqlx::query_as(
            "SELECT d.id,d.customer_id,d.customer_name,d.created_at,
        jsonb_agg(jsonb_build_object('product_unit_id',l.product_unit_id,'name',l.product_name,'unit',l.unit_name,
        'quantity',l.quantity,'price',l.unit_price::text) ORDER BY l.position) AS lines,
        SUM(l.quantity*l.unit_price) AS total FROM order_drafts d
        JOIN order_lines l ON d.id=l.draft_id GROUP BY d.id ORDER BY d.id DESC LIMIT 100",
        )
        .fetch_all(&pool)
        .await?,
    ))
}

pub async fn create(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(input): Json<DraftRequest>,
) -> Result<Json<i64>, ApiError> {
    for permission in ["orders:create", "pricing:calculate", "products:read"] {
        check_permission(&claims, permission)?;
    }
    if input.customer_id.is_some() {
        check_permission(&claims, "customers:read")?;
    }
    if !(1..=50).contains(&input.lines.len()) {
        return Err(ApiError::BadRequest(
            "每张草稿需要 1 至 50 个商品单位".into(),
        ));
    }
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
        .execute(&mut *tx)
        .await?;
    let items = input
        .lines
        .iter()
        .map(|line| (line.product_unit_id, line.quantity))
        .collect();
    let quotes = PricingEngine::calculate_cart_prices(&mut *tx, items, input.customer_id).await?;
    if quotes.len() != input.lines.len()
        || input
            .lines
            .iter()
            .zip(quotes)
            .any(|(line, quote)| line.expected_price != quote.final_price)
    {
        return Err(ApiError::Conflict("价格已变动，请重新核价".into()));
    }
    let customer = match input.customer_id {
        Some(id) => {
            sqlx::query_scalar::<_, String>("SELECT name FROM customers WHERE id=$1 AND is_active")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?
        }
        None => "散客".into(),
    };
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO order_drafts(customer_id,customer_name,created_by)
        VALUES ($1,$2,$3) RETURNING id",
    )
    .bind(input.customer_id)
    .bind(customer)
    .bind(claims.sub)
    .fetch_one(&mut *tx)
    .await?;
    for (index, line) in input.lines.into_iter().enumerate() {
        sqlx::query("INSERT INTO order_lines (draft_id,position,product_unit_id,product_name,unit_name,quantity,unit_price)
            SELECT $1,$2,u.id,p.name,u.unit_name,$4,$5 FROM product_units u
            JOIN products p ON p.id=u.product_id WHERE u.id=$3 AND u.is_salable AND u.is_active AND p.is_active
            RETURNING position")
            .bind(id).bind(index as i16).bind(line.product_unit_id).bind(line.quantity).bind(line.expected_price)
            .fetch_one(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Json(id))
}

pub async fn remove(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<axum::http::StatusCode, ApiError> {
    check_permission(&claims, "orders:delete")?;
    sqlx::query("DELETE FROM order_drafts WHERE id=$1 RETURNING id")
        .bind(id)
        .fetch_one(&pool)
        .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
