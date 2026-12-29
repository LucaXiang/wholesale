//! A sale and all of its stock movements commit together. Printing is deliberately separate.
use crate::{
    api::{error::ApiError, middleware::auth::check_permission},
    dto::Claims,
    services::pricing::PricingEngine,
};
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, types::Json as DbJson};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub product_unit_id: i64,
    pub quantity: i32,
    pub expected_price: Decimal,
}
#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "lowercase")]
enum Payment {
    Cash,
    Card,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Checkout {
    request_id: Uuid,
    customer_id: Option<i64>,
    draft_id: Option<i64>,
    payment: Payment,
    received: Decimal,
    lines: Vec<Item>,
}
#[derive(sqlx::FromRow, Serialize, Deserialize, Debug)]
pub struct SoldItem {
    pub name: String,
    pub sku: String,
    pub unit: String,
    pub quantity: i32,
    pub price: Decimal,
}
#[derive(sqlx::FromRow, Serialize, Debug)]
pub struct Sale {
    pub id: i64,
    pub cashier: String,
    pub customer_name: String,
    pub payment: String,
    pub total: Decimal,
    pub received: Decimal,
    pub change_due: Decimal,
    pub lines: DbJson<Vec<SoldItem>>,
    pub created_at: DateTime<Utc>,
    pub refunded_at: Option<DateTime<Utc>>,
    pub refunded_by: Option<String>,
    pub refund_reason: Option<String>,
    #[sqlx(default)]
    pub print_status: Option<String>,
}
#[derive(Deserialize)]
pub struct Search {
    q: Option<String>,
    before: Option<i64>,
    unit_id: Option<i64>,
}

#[derive(sqlx::FromRow, Serialize)]
pub struct Entry {
    id: i64,
    product_id: i64,
    name: String,
    sku: String,
    barcode: Option<String>,
    unit: String,
    category: String,
    stock: i32,
    factor: Decimal,
    price: Decimal,
}

pub async fn catalog(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(search): Query<Search>,
) -> Result<Json<Vec<Entry>>, ApiError> {
    check_permission(&claims, "products:read")?;
    let query = search.q.unwrap_or_default();
    let entries = sqlx::query_as::<_, Entry>(
        r#"SELECT u.id, p.id AS product_id, p.name, p.sku, u.barcode, u.unit_name AS unit,
                  c.name AS category, p.stock_quantity AS stock, u.conversion_factor AS factor,
                  p.price * u.conversion_factor * u.price_multiplier AS price
           FROM product_units u
           JOIN products p ON p.id = u.product_id
           JOIN categories c ON c.id = p.category_id
           WHERE p.is_active AND u.is_active AND u.is_salable
             AND ($2::bigint IS NULL OR u.id = $2)
             AND ($1 = '' OR u.barcode = $1 OR strpos(lower(p.name), lower($1)) > 0
                  OR strpos(lower(p.sku), lower($1)) > 0 OR strpos(lower(p.name_es), lower($1)) > 0
                  OR p.product_id::text = $1 OR strpos(lower(c.name), lower($1)) > 0)
           ORDER BY COALESCE(u.barcode = $1, false) DESC, (lower(p.sku) = lower($1)) DESC,
                    p.id, u.level, u.id
           LIMIT 48"#,
    )
    .bind(query.trim())
    .bind(search.unit_id)
    .fetch_all(&pool)
    .await?;
    Ok(Json(entries))
}
pub async fn list(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(search): Query<Search>,
) -> Result<Json<Vec<Sale>>, ApiError> {
    check_permission(&claims, "sales:read")?;
    let query = search.q.unwrap_or_default();
    let rows = sqlx::query_as(
        "SELECT s.*, (SELECT a.status FROM receipt_attempts a
                      WHERE a.sale_id = s.id AND a.refund = (s.refunded_at IS NOT NULL)
                      ORDER BY a.id DESC LIMIT 1) AS print_status
         FROM retail_sales s
         WHERE ($2::bigint IS NULL OR s.id < $2)
           AND ($1 = '' OR s.id::text = $1 OR strpos(lower(customer_name), lower($1)) > 0
                OR strpos(lower(cashier), lower($1)) > 0)
         ORDER BY s.id DESC LIMIT 50",
    )
    .bind(query.trim().trim_start_matches('#'))
    .bind(search.before)
    .fetch_all(&pool)
    .await?;
    Ok(Json(rows))
}

/// No transaction remains open while the terminal is sending bytes.
pub struct PrintAttempt {
    pub sale: Sale,
    pub copy: bool,
    id: i64,
}

pub async fn begin_print(
    pool: &PgPool,
    claims: &Claims,
    id: i64,
    automatic: bool,
    copy: bool,
) -> Result<Option<PrintAttempt>, ApiError> {
    check_permission(claims, "sales:read")?;
    check_permission(claims, "sales:print")?;
    let mut tx = pool.begin().await?;
    let sale = sqlx::query_as::<_, Sale>("SELECT * FROM retail_sales WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let refund = sale.refunded_at.is_some();
    let previous: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM receipt_attempts WHERE sale_id=$1 AND refund=$2)",
    )
    .bind(id)
    .bind(refund)
    .fetch_one(&mut *tx)
    .await?;
    if automatic && previous {
        return Ok(None);
    }
    let copy = previous || copy;
    let id = sqlx::query_scalar(
        "INSERT INTO receipt_attempts(sale_id,refund,operator_id,is_copy)
        VALUES($1,$2,$3,$4) RETURNING id",
    )
    .bind(id)
    .bind(refund)
    .bind(claims.sub)
    .bind(copy)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(PrintAttempt { sale, copy, id }))
}
impl PrintAttempt {
    pub async fn finish(self, pool: &PgPool, submitted: bool) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE receipt_attempts SET status=$2,finished_at=clock_timestamp() WHERE id=$1",
        )
        .bind(self.id)
        .bind(if submitted {
            "submitted"
        } else {
            "unconfirmed"
        })
        .execute(pool)
        .await?;
        Ok(())
    }
}

#[derive(Deserialize)]
pub struct Period {
    from: DateTime<Utc>,
    until: DateTime<Utc>,
}
#[derive(sqlx::FromRow, Serialize)]
pub struct Totals {
    sales: i64,
    refunds: i64,
    gross: Decimal,
    refunded: Decimal,
    cash: Decimal,
    card: Decimal,
}
pub async fn summary(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Query(period): Query<Period>,
) -> Result<Json<Totals>, ApiError> {
    check_permission(&claims, "sales:read")?;
    if period.until <= period.from || period.until - period.from > chrono::Duration::days(32) {
        return Err(ApiError::BadRequest("请选择 1 至 31 天".into()));
    }
    let totals = sqlx::query_as(
        "WITH events AS (
            SELECT total AS amount, payment, false AS refund FROM retail_sales
            WHERE created_at >= $1 AND created_at < $2
            UNION ALL
            SELECT -total, payment, true FROM retail_sales
            WHERE refunded_at >= $1 AND refunded_at < $2
         )
         SELECT COUNT(*) FILTER (WHERE NOT refund) sales, COUNT(*) FILTER (WHERE refund) refunds,
                COALESCE(SUM(amount) FILTER (WHERE NOT refund), 0) gross,
                COALESCE(-SUM(amount) FILTER (WHERE refund), 0) refunded,
                COALESCE(SUM(amount) FILTER (WHERE payment = 'cash'), 0) cash,
                COALESCE(SUM(amount) FILTER (WHERE payment = 'card'), 0) card
         FROM events",
    )
    .bind(period.from)
    .bind(period.until)
    .fetch_one(&pool)
    .await?;
    Ok(Json(totals))
}

fn conflict(message: &str) -> ApiError {
    ApiError::Conflict(message.into())
}
fn retryable(error: &ApiError) -> bool {
    let ApiError::DatabaseError(sqlx::Error::Database(db)) = error else {
        return false;
    };
    matches!(db.code().as_deref(), Some("40001" | "40P01"))
        || db.constraint() == Some("retail_sales_request_id_key")
}

pub async fn checkout(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Json(input): Json<Checkout>,
) -> Result<Json<Sale>, ApiError> {
    for perm in [
        "sales:create",
        "sales:read",
        "pricing:calculate",
        "products:read",
    ] {
        check_permission(&claims, perm)?
    }
    if input.customer_id.is_some() {
        check_permission(&claims, "customers:read")?
    }
    if input.draft_id.is_some() {
        check_permission(&claims, "orders:read")?;
        check_permission(&claims, "orders:delete")?
    }
    let mut ids = BTreeSet::new();
    if input.request_id.is_nil()
        || !(1..=50).contains(&input.lines.len())
        || input.lines.iter().any(|i| {
            i.quantity < 1
                || !ids.insert(i.product_unit_id)
                || i.expected_price.is_sign_negative()
                || i.expected_price > Decimal::from(99_999_999) + Decimal::new(99, 2)
        })
    {
        return Err(ApiError::BadRequest(
            "请检查收款编号、商品、单价和数量，重复规格请合并".into(),
        ));
    }
    // Concurrent registers may invalidate a repeatable-read snapshot. Never reuse that transaction.
    for _ in 0..3 {
        match book(&pool, &claims, &input).await {
            Err(e) if retryable(&e) => continue,
            result => return result.map(Json),
        }
    }
    Err(conflict("库存正在变动，请重新核价后收款"))
}
async fn book(pool: &PgPool, claims: &Claims, input: &Checkout) -> Result<Sale, ApiError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
        .execute(&mut *tx)
        .await?;
    let request =
        serde_json::to_value(input).map_err(|_| ApiError::BadRequest("收款请求无效".into()))?;
    if let Some((id, same)) = sqlx::query_as::<_, (i64, bool)>(
        "SELECT id,operator_id=$2 AND request=$3 FROM retail_sales WHERE request_id=$1",
    )
    .bind(input.request_id)
    .bind(claims.sub)
    .bind(&request)
    .fetch_optional(&mut *tx)
    .await?
    {
        if !same {
            return Err(conflict("该收款编号已被使用，请核对销售记录"));
        }
        return Ok(sqlx::query_as("SELECT * FROM retail_sales WHERE id=$1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?);
    }
    if let Some(id) = input.draft_id {
        let deleted = sqlx::query("DELETE FROM order_drafts WHERE id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if deleted.rows_affected() != 1 {
            return Err(conflict("这张挂单已处理，请核对销售记录"));
        }
    }
    let ids: Vec<_> = input.lines.iter().map(|i| i.product_unit_id).collect();
    let units = sqlx::query_as::<_, (i64, i64, String, String, String)>(
        "SELECT u.id,p.id,p.name,p.sku,u.unit_name
 FROM products p JOIN product_units u ON u.product_id=p.id
 WHERE u.id=ANY($1) AND p.is_active AND u.is_active AND u.is_salable
 ORDER BY p.id,u.id FOR UPDATE OF p,u",
    )
    .bind(&ids)
    .fetch_all(&mut *tx)
    .await?;
    let units: BTreeMap<_, _> = units
        .into_iter()
        .map(|(uid, pid, n, s, u)| (uid, (pid, n, s, u)))
        .collect();
    if units.len() != ids.len() {
        return Err(conflict("商品或规格已停用，请检查购物车"));
    }
    let prices = PricingEngine::calculate_cart_prices(
        &mut *tx,
        input
            .lines
            .iter()
            .map(|i| (i.product_unit_id, i.quantity))
            .collect(),
        input.customer_id,
    )
    .await?;
    let mut total = Decimal::ZERO;
    let mut lines = Vec::new();
    for (item, quote) in input.lines.iter().zip(prices) {
        if item.expected_price != quote.final_price {
            return Err(conflict("价格已变动，请重新核价"));
        }
        let (_, name, sku, unit) = &units[&item.product_unit_id];
        total += quote.final_price * Decimal::from(item.quantity);
        lines.push(SoldItem {
            name: name.clone(),
            sku: sku.clone(),
            unit: unit.clone(),
            quantity: item.quantity,
            price: quote.final_price,
        });
    }
    if total <= Decimal::ZERO
        || input.received < total
        || input.received.round_dp(2) != input.received
        || (matches!(input.payment, Payment::Card) && input.received != total)
    {
        return Err(ApiError::BadRequest(
            "实收金额无效，请核对收款方式和金额".into(),
        ));
    }
    let customer: String = match input.customer_id {
        Some(cid) => {
            sqlx::query_scalar("SELECT name FROM customers WHERE id=$1 AND is_active")
                .bind(cid)
                .fetch_one(&mut *tx)
                .await?
        }
        None => "散客".into(),
    };
    let sale = sqlx::query_as::<_, Sale>(
        "INSERT INTO retail_sales(request_id, request, operator_id, cashier, customer_name,
                                  payment, total, received, lines)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING *",
    )
    .bind(input.request_id)
    .bind(&request)
    .bind(claims.sub)
    .bind(&claims.username)
    .bind(customer)
    .bind(match input.payment {
        Payment::Cash => "cash",
        Payment::Card => "card",
    })
    .bind(total)
    .bind(input.received)
    .bind(DbJson(lines))
    .fetch_one(&mut *tx)
    .await?;
    for line in &input.lines {
        sqlx::query(
            "INSERT INTO inventory_records(product_id, product_unit_id, record_type, quantity,
                                           unit_price, note, sale_id)
             VALUES ($1,$2,'OUT',$3,$4,$5,$6)",
        )
        .bind(units[&line.product_unit_id].0)
        .bind(line.product_unit_id)
        .bind(line.quantity)
        .bind(line.expected_price)
        .bind(format!("零售 #{}", sale.id))
        .bind(sale.id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(sale)
}

#[derive(Deserialize)]
pub struct Refund {
    reason: String,
}
pub async fn refund(
    Extension(claims): Extension<Claims>,
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(input): Json<Refund>,
) -> Result<Json<Sale>, ApiError> {
    check_permission(&claims, "sales:read")?;
    check_permission(&claims, "sales:refund")?;
    let reason = input.reason.trim();
    if reason.is_empty() || reason.chars().count() > 160 {
        return Err(ApiError::BadRequest("请填写 1 至 160 字的退货原因".into()));
    }
    let mut tx = pool.begin().await?;
    let original = sqlx::query_as::<_, Sale>("SELECT * FROM retail_sales WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    if original.refunded_at.is_some() {
        return Err(conflict("本单已经退货，请勿重复退款"));
    }
    // Lock in product order, as in checkout. Each statement must finish its AFTER
    // trigger before the next unit of the same product snapshots stock and cost.
    let movements = sqlx::query_scalar::<_, i64>(
        "SELECT m.id FROM inventory_records m JOIN products p ON p.id = m.product_id
         WHERE m.sale_id = $1 AND m.record_type = 'OUT'
         ORDER BY p.id, m.id FOR UPDATE OF p",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    if movements.len() != original.lines.len() {
        return Err(conflict("销售流水不完整，请核对库存"));
    }
    for movement in movements {
        sqlx::query(
            "INSERT INTO inventory_records(product_id, product_unit_id, record_type, quantity,
                                          unit_price, note, sale_id, reversal_of)
             SELECT product_id, product_unit_id, 'IN', quantity, unit_price, $2, sale_id, id
             FROM inventory_records WHERE id = $1",
        )
        .bind(movement)
        .bind(format!("零售退货 #{id}"))
        .execute(&mut *tx)
        .await?;
    }
    let row = sqlx::query_as(
        "UPDATE retail_sales SET refunded_at = clock_timestamp(), refunded_by = $1,
                                 refund_reason = $2 WHERE id = $3 RETURNING *",
    )
    .bind(claims.username)
    .bind(reason)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(row))
}
