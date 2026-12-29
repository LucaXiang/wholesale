// SQLx provisions a new database per test. Never import fixtures into the application database.
use api_server::{api::create_router, services::AuthService};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;
use tower::ServiceExt;

struct Client {
    app: Router,
    token: String,
}
impl Client {
    async fn new(pool: &PgPool) -> Self {
        sqlx::raw_sql(include_str!("../demo.sql"))
            .execute(pool)
            .await
            .unwrap();
        let app = create_router(
            pool.clone(),
            Arc::new(AuthService::new("x".repeat(64), 86400)),
            Some("https://client.test"),
        );
        let mut client = Self {
            app,
            token: String::new(),
        };
        let login = client
            .request(
                "POST",
                "/auth/login",
                json!({"username":"admin","password":"admin123"}),
                200,
            )
            .await;
        client.token = login["token"].as_str().unwrap().into();
        client
    }
    async fn request(&self, method: &str, path: &str, data: Value, status: u16) -> Value {
        let (code, result) = self.send(method, path, data).await;
        assert_eq!(code, status, "{method} {path}: {result}");
        result
    }
    async fn send(&self, method: &str, path: &str, data: Value) -> (u16, Value) {
        let mut req = Request::builder()
            .method(method)
            .uri(format!("/api{path}"))
            .header("Content-Type", "application/json");
        if !self.token.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", self.token));
        }
        let response = self
            .app
            .clone()
            .oneshot(req.body(Body::from(data.to_string())).unwrap())
            .await
            .unwrap();
        let code = response.status().as_u16();
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        (
            code,
            serde_json::from_slice(&body).unwrap_or_else(|_| json!(String::from_utf8_lossy(&body))),
        )
    }
}

#[sqlx::test]
async fn session_permissions_cors_and_pagination(pool: PgPool) {
    let c = Client::new(&pool).await;
    for (origin, allowed) in [("https://client.test", true), ("https://other.test", false)] {
        let response = c
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .header("origin", origin)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response
                .headers()
                .contains_key("access-control-allow-origin"),
            allowed
        );
    }
    assert_eq!(
        c.request("GET", "/users?search=admin", Value::Null, 200)
            .await["total"],
        1
    );
    c.request("GET", "/products?page_size=0", Value::Null, 400)
        .await;
    let result = c
        .request(
            "GET",
            "/products?search_key=sku&search=SKU003",
            Value::Null,
            200,
        )
        .await;
    assert_eq!(result["total"], 1);
    assert_eq!(result["items"][0]["sku"], "SKU003");
    c.request("POST", "/auth/logout", Value::Null, 200).await;
    c.request("GET", "/auth/me", Value::Null, 401).await;
    sqlx::query("UPDATE users SET permissions='[\"products:*\",\"pricing:calculate\"]' WHERE username='admin'")
        .execute(&pool)
        .await
        .unwrap();
    let limited = Client {
        token: c
            .request(
                "POST",
                "/auth/login",
                json!({"username":"admin","password":"admin123"}),
                200,
            )
            .await["token"]
            .as_str()
            .unwrap()
            .into(),
        app: c.app,
    };
    limited.request("GET", "/overview", Value::Null, 200).await;
    let item = json!({"product_unit_id":1, "quantity":1});
    limited
        .request("POST", "/pricing/calculate", item.clone(), 200)
        .await;
    for endpoint in ["/pricing/calculate", "/pricing/calculate-detailed"] {
        limited
            .request(
                "POST",
                endpoint,
                json!({"product_unit_id":1, "quantity":1, "customer_id":1}),
                403,
            )
            .await;
    }
    limited
        .request(
            "POST",
            "/pricing/calculate-batch",
            json!({"customer_id":1,"items":[item]}),
            403,
        )
        .await;
    limited.request("GET", "/users", Value::Null, 403).await;
    limited.request("GET", "/orders", Value::Null, 403).await;
    sqlx::query("UPDATE users SET permissions='[]' WHERE username='admin'")
        .execute(&pool)
        .await
        .unwrap();
    limited.request("GET", "/overview", Value::Null, 401).await;
}

async fn stock(pool: &PgPool) -> i32 {
    sqlx::query_scalar("SELECT stock_quantity FROM products WHERE id=1")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn inventory_replay_and_concurrent_withdrawals(pool: PgPool) {
    let c = Client::new(&pool).await;
    let path = "/inventory-records";
    let mut purchase = json!({"product_id":1,"product_unit_id":3,"quantity":2,"unit_price":"72.00","record_type":"IN"});
    let entry = c.request("POST", path, purchase.clone(), 200).await;
    let id = format!("{path}/{}", entry["id"]);
    assert_eq!(entry["base_quantity"], 48);
    assert_eq!(entry["total_price"], "144.00");
    assert_eq!(stock(&pool).await, 1048);
    purchase["product_unit_id"] = json!(4);
    c.request("POST", path, purchase.clone(), 400).await;
    purchase["total_price"] = json!(0);
    c.request("POST", path, purchase, 422).await;
    sqlx::query("UPDATE product_units SET conversion_factor=12 WHERE id=3")
        .execute(&pool)
        .await
        .unwrap();
    let sale = json!({"product_id":1,"quantity":700,"record_type":"OUT","unit_price":3});
    let (a, b) = tokio::join!(
        c.send("POST", path, sale.clone()),
        c.send("POST", path, sale)
    );
    let mut codes = [a.0, b.0];
    codes.sort();
    assert_eq!(codes, [200, 400]);
    assert_eq!(stock(&pool).await, 348);
    c.request("PUT", &id, json!({"quantity":1}), 200).await;
    assert_eq!(stock(&pool).await, 324);
    c.request("DELETE", &id, Value::Null, 200).await;
    assert_eq!(stock(&pool).await, 300);
    let cost: String = sqlx::query_scalar("SELECT cost_price::text FROM products WHERE id=1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cost, "2.00");
}

#[sqlx::test]
async fn tier_quote_and_draft_without_stock_movement(pool: PgPool) {
    let c = Client::new(&pool).await;
    sqlx::query("INSERT INTO tier_prices(product_unit_id,min_quantity,price) VALUES(1,10,2.50)")
        .execute(&pool)
        .await
        .unwrap();
    let line = json!({"product_unit_id":1,"quantity":10});
    let quote = c
        .request("POST", "/pricing/calculate", line.clone(), 200)
        .await;
    assert_eq!(quote["final_price"], "2.50");
    let batch = c
        .request(
            "POST",
            "/pricing/calculate-batch",
            json!({"items":[line,{"product_unit_id":1,"quantity":1},line]}),
            200,
        )
        .await;
    assert_eq!(batch["items"][0], quote);
    assert_eq!(batch["items"][1]["final_price"], "3.00");
    assert_eq!(batch["items"][2], quote);
    let mut draft = json!({"lines":[line]});
    draft["lines"][0]["expected_price"] = json!("3.00");
    c.request("POST", "/orders", draft.clone(), 409).await;
    draft["lines"][0]["expected_price"] = quote["final_price"].clone();
    let id = c.request("POST", "/orders", draft, 200).await;
    let list = c.request("GET", "/orders", Value::Null, 200).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["total"], "25.00");
    c.request("DELETE", &format!("/orders/{id}"), Value::Null, 204)
        .await;
    assert_eq!(stock(&pool).await, 1000);
}

#[sqlx::test]
async fn product_and_base_unit_are_atomic(pool: PgPool) {
    let c = Client::new(&pool).await;
    let item = json!({"supplier_id":1,"category_id":1,"name":"Sample","sku":"TEST-1","product_id":98000001,"tax_rate":21,"price":"49.50","stock_quantity":0,"base_unit":"瓶"});
    let mut bad = item.clone();
    bad["sku"] = json!("TEST-2");
    bad["product_id"] = json!(98000002);
    bad["category_id"] = json!(9999999);
    c.request("POST", "/products/bulk", json!({"items":[item,bad]}), 400)
        .await;
    let product = c.request("POST", "/products", item, 200).await;
    let units = c
        .request(
            "GET",
            &format!("/product-units/product/{}", product["id"]),
            Value::Null,
            200,
        )
        .await;
    assert_eq!(units[0]["unit_name"], "瓶");
    assert_eq!(units[0]["is_default"], true);
}

#[sqlx::test]
async fn inherited_and_tag_prices_follow_the_same_priority_for_detailed_quotes(pool: PgPool) {
    let c = Client::new(&pool).await;
    sqlx::raw_sql(
        "UPDATE customer_groups SET parent_group_id=2 WHERE id=1;
  INSERT INTO tags(name,color) VALUES('Sale','#123456');
  INSERT INTO product_unit_tags(product_unit_id,tag_id) VALUES(1,1);
  INSERT INTO pricing_rules(name,target_type,target_id,scope,scope_id,modifier_type,modifier_value)
  VALUES ('Inherited','GROUP',2,'PRODUCT',1,'PERCENTAGE',-10),
  ('Category','CUSTOMER',1,'CATEGORY',1,'PERCENTAGE',-15),
  ('Tagged','CUSTOMER',1,'TAG',1,'PERCENTAGE',-20);
  UPDATE pricing_rules SET valid_until=NOW()-INTERVAL '1 hour' WHERE name='Category';",
    )
    .execute(&pool)
    .await
    .unwrap();
    let req = json!({"product_unit_id":1,"customer_id":1,"quantity":1});
    let simple = c
        .request("POST", "/pricing/calculate", req.clone(), 200)
        .await;
    let detailed = c
        .request("POST", "/pricing/calculate-detailed", req.clone(), 200)
        .await;
    assert_eq!(simple["applied_rule"]["priority"], 8);
    assert_eq!(simple["final_price"], "2.40");
    assert_eq!(simple["final_price"], detailed["final_price"]);
    sqlx::query("UPDATE pricing_rules SET is_active=false WHERE name='Tagged'")
        .execute(&pool)
        .await
        .unwrap();
    let inherited = c.request("POST", "/pricing/calculate", req, 200).await;
    assert_eq!(inherited["applied_rule"]["priority"], 5);
    assert_eq!(inherited["final_price"], "2.70");
}

#[sqlx::test]
async fn failed_tier_replacement_and_duplicate_barcodes_roll_back_all_changes(pool: PgPool) {
    let c = Client::new(&pool).await;
    let tier = json!({"min_quantity":4,"price":"60.00"});
    c.request(
        "PUT",
        "/product-units/3",
        json!({"tier_prices":[tier]}),
        200,
    )
    .await;
    c.request(
        "PUT",
        "/product-units/3",
        json!({"unit_name":"bad","tier_prices":[tier,tier]}),
        409,
    )
    .await;
    let previous = c.request("GET", "/product-units/3", Value::Null, 200).await;
    assert_eq!(previous["unit_name"], "箱(24罐)");
    assert_eq!(previous["tier_prices"][0]["price"], "60.00");
    let unit = json!({"product_id":1,"unit_name":"一打","level":1,"barcode":"test-duplicate","conversion_factor":"12"});
    let mut other = unit.clone();
    other["unit_name"] = json!("两打");
    c.request("POST", "/product-units/batch", json!([unit, other]), 409)
        .await;
    c.request("POST", "/product-units", unit, 201).await;
}

fn cash_sale(id: uuid::Uuid, count: i32) -> Value {
    json!({"request_id":id,"payment":"cash","received":"3000.00",
        "lines":[{"product_unit_id":3,"quantity":count,"expected_price":"72.00"}]})
}
#[sqlx::test]
async fn retail_payment_stock_refund_and_report(pool: PgPool) {
    let c = Client::new(&pool).await;
    let catalog = c
        .request("GET", "/retail/catalog?q=6900000000012", Value::Null, 200)
        .await;
    assert_eq!(catalog[0]["id"], 3);
    let id = uuid::Uuid::new_v4();
    let mut payload = cash_sale(id, 2);
    payload["received"] = json!("150.00");
    let (a, b) = tokio::join!(
        c.request("POST", "/sales", payload.clone(), 200),
        c.request("POST", "/sales", payload.clone(), 200)
    );
    assert_eq!(a, b);
    assert_eq!(a["total"], "144.00");
    assert_eq!(a["change_due"], "6.00");
    assert_eq!(stock(&pool).await, 952);
    c.request("POST", "/sales", cash_sale(id, 1), 409).await;
    let movement: i64 =
        sqlx::query_scalar("SELECT id FROM inventory_records WHERE sale_id IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    c.request(
        "DELETE",
        &format!("/inventory-records/{movement}"),
        Value::Null,
        400,
    )
    .await;
    c.request(
        "PUT",
        &format!("/inventory-records/{movement}"),
        json!({"quantity":4}),
        400,
    )
    .await;
    sqlx::query("UPDATE product_units SET conversion_factor=12,is_active=false WHERE id=3")
        .execute(&pool)
        .await
        .unwrap();
    let path = format!("/sales/{}/refund", a["id"]);
    c.request("POST", &path, json!({"reason":"退货"}), 200)
        .await;
    c.request("POST", &path, json!({"reason":"重复退货"}), 409)
        .await;
    assert_eq!(stock(&pool).await, 1000);
    let cost: rust_decimal::Decimal =
        sqlx::query_scalar("SELECT cost_price FROM products WHERE id=1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(cost, rust_decimal::Decimal::from(2));
    let totals = c
        .request(
            "GET",
            "/sales/summary?from=2026-01-01T00:00:00Z&until=2026-12-01T00:00:00Z",
            Value::Null,
            400,
        )
        .await;
    assert!(totals["error"].is_object());
    let now = chrono::Utc::now();
    let report = format!(
        "/sales/summary?from={}&until={}",
        (now - chrono::Duration::days(1)).format("%FT%TZ"),
        (now + chrono::Duration::days(1)).format("%FT%TZ")
    );
    let totals = c.request("GET", &report, Value::Null, 200).await;
    assert_eq!(
        totals["cash"]
            .as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap(),
        rust_decimal::Decimal::ZERO
    );
    assert_eq!(totals["refunded"], "144.00");
    assert_eq!(totals["sales"], 1);
    let history = c.request("GET", "/sales", Value::Null, 200).await;
    assert_eq!(history[0]["refund_reason"], "退货");
}

#[sqlx::test]
async fn retail_checkout_is_atomic_and_reprices(pool: PgPool) {
    let c = Client::new(&pool).await;
    let mut bad = cash_sale(uuid::Uuid::new_v4(), 1);
    bad["received"] = json!("71.99");
    c.request("POST", "/sales", bad.clone(), 400).await;
    bad["payment"] = json!("card");
    bad["received"] = json!("80");
    c.request("POST", "/sales", bad.clone(), 400).await;
    bad["received"] = json!("72");
    bad["lines"][0]["expected_price"] = json!("69");
    c.request("POST", "/sales", bad.clone(), 409).await;
    bad["lines"][0]["expected_price"] = json!("72");
    let draft = c
        .request("POST", "/orders", json!({"lines":bad["lines"]}), 200)
        .await;
    bad["draft_id"] = draft;
    let mut insufficient = bad.clone();
    insufficient["lines"]
        .as_array_mut()
        .unwrap()
        .push(json!({"product_unit_id":4,"quantity":501,"expected_price":"2.50"}));
    insufficient["received"] = json!("1324.50");
    c.request("POST", "/sales", insufficient, 400).await;
    assert_eq!(stock(&pool).await, 1000);
    assert_eq!(
        c.request("GET", "/sales", Value::Null, 200).await,
        json!([])
    );
    c.request("POST", "/sales", bad.clone(), 200).await;
    bad["request_id"] = json!(uuid::Uuid::new_v4());
    c.request("POST", "/sales", bad, 409).await;
    assert_eq!(stock(&pool).await, 976);
    assert_eq!(
        c.request("GET", "/orders", Value::Null, 200).await,
        json!([])
    );
}

#[sqlx::test]
async fn retail_two_registers_cannot_oversell(pool: PgPool) {
    let c = Client::new(&pool).await;
    let (a, b) = tokio::join!(
        c.send("POST", "/sales", cash_sale(uuid::Uuid::new_v4(), 30)),
        c.send("POST", "/sales", cash_sale(uuid::Uuid::new_v4(), 30))
    );
    let mut codes = [a.0, b.0];
    codes.sort();
    assert_eq!(codes, [200, 400], "{a:?} {b:?}");
    assert_eq!(stock(&pool).await, 280);
}

#[sqlx::test]
async fn print_attempts_are_authorized_and_auto_print_is_not_replayed(pool: PgPool) {
    use api_server::{api::routes::retail::begin_print, dto::Claims};
    let client = Client::new(&pool).await;
    let sale = client
        .request("POST", "/sales", cash_sale(uuid::Uuid::new_v4(), 1), 200)
        .await;
    let id = sale["id"].as_i64().unwrap();
    let mut claims = Claims {
        sub: 1,
        username: "test".into(),
        permissions: vec!["sales:read".into()],
        jti: uuid::Uuid::new_v4(),
        iat: 0,
        exp: 0,
    };
    assert!(begin_print(&pool, &claims, id, false, false).await.is_err());
    claims.permissions.push("sales:print".into());
    let first = begin_print(&pool, &claims, id, true, false)
        .await
        .unwrap()
        .unwrap();
    assert!(!first.copy);
    assert!(
        begin_print(&pool, &claims, id, true, false)
            .await
            .unwrap()
            .is_none()
    );
    first.finish(&pool, false).await.unwrap();
    let read = client.request("GET", "/sales", Value::Null, 200).await;
    assert_eq!(read[0]["print_status"], "unconfirmed");
    let retry = begin_print(&pool, &claims, id, false, false)
        .await
        .unwrap()
        .unwrap();
    assert!(retry.copy);
    retry.finish(&pool, true).await.unwrap();
    assert_eq!(stock(&pool).await, 976);
    client
        .request(
            "POST",
            &format!("/sales/{id}/refund"),
            json!({"reason":"退货"}),
            200,
        )
        .await;
    let refund = begin_print(&pool, &claims, id, true, false)
        .await
        .unwrap()
        .unwrap();
    assert!(!refund.copy);
    assert!(refund.sale.refunded_at.is_some());
}

#[sqlx::test]
async fn refund_restores_mixed_units_of_one_product(pool: PgPool) {
    let c = Client::new(&pool).await;
    let mut cart = cash_sale(uuid::Uuid::new_v4(), 2);
    cart["lines"]
        .as_array_mut()
        .unwrap()
        .push(json!({"product_unit_id":1,"quantity":3,"expected_price":"3.00"}));
    let sale = c.request("POST", "/sales", cart, 200).await;
    assert_eq!(stock(&pool).await, 949);
    let path = format!("/sales/{}/refund", sale["id"]);
    let (a, b) = tokio::join!(
        c.send("POST", &path, json!({"reason":"退货"})),
        c.send("POST", &path, json!({"reason":"退货"}))
    );
    let mut codes = [a.0, b.0];
    codes.sort();
    assert_eq!(codes, [200, 409]);
    assert_eq!(stock(&pool).await, 1000);
}
