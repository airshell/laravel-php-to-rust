//! Database Write & Side-Effect Parity Test Template
//!
//! Copy this file into your target Laravel for Rust project's `tests/` directory.
//! Requires `reqwest`, `serde_json`, `sqlx` (with `postgres` + `runtime-tokio`), and `tokio`
//! in `[dev-dependencies]`. Adapt `PgPool` to `SqlitePool` or `MySqlPool` if needed.
//!
//! Always run against **isolated, identically seeded test databases** — never production.

use reqwest::{Client, Method};
use serde_json::Value;
use sqlx::{PgPool, Row};
use std::env;

const VOLATILE_COLUMNS: &[&str] = &["id", "created_at", "updated_at", "remember_token"];

struct DbParityConfig {
    php_base: String,
    rust_base: String,
    php_db_url: String,
    rust_db_url: String,
    bearer_token: Option<String>,
}

impl DbParityConfig {
    fn from_env() -> Self {
        Self {
            php_base: env::var("LEGACY_PHP_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".into()),
            rust_base: env::var("RUST_APP_URL").unwrap_or_else(|_| "http://127.0.0.1:3000".into()),
            php_db_url: env::var("PHP_DATABASE_URL")
                .expect("PHP_DATABASE_URL must point to an isolated PHP test database"),
            rust_db_url: env::var("RUST_DATABASE_URL")
                .expect("RUST_DATABASE_URL must point to an isolated Rust test database"),
            bearer_token: env::var("PARITY_BEARER_TOKEN").ok(),
        }
    }
}

fn strip_volatile_fields(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for col in VOLATILE_COLUMNS {
                map.remove(*col);
            }
            for v in map.values_mut() {
                strip_volatile_fields(v);
            }
        }
        Value::Array(items) => {
            for item in items {
                strip_volatile_fields(item);
            }
        }
        _ => {}
    }
}

async fn send_request(
    client: &Client,
    url: &str,
    method: Method,
    body: Option<&Value>,
    bearer_token: Option<&str>,
) -> reqwest::Response {
    let mut req = client
        .request(method, url)
        .header("Accept", "application/json");
    if let Some(token) = bearer_token {
        req = req.bearer_auth(token);
    }
    if let Some(payload) = body {
        req = req.json(payload);
    }
    req.send().await.expect("HTTP request failed")
}

/// Snapshots all rows of `table` ordered by `order_by` as JSON objects for comparison.
async fn fetch_table_rows(pool: &PgPool, table: &str, order_by: &str) -> Vec<Value> {
    let query = format!(
        "SELECT row_to_json(t) AS row_json FROM (SELECT * FROM {table} ORDER BY {order_by}) t"
    );
    let rows = sqlx::query(&query)
        .fetch_all(pool)
        .await
        .expect("Failed to snapshot table");

    rows.into_iter()
        .map(|row| {
            let mut val: Value = row.get("row_json");
            strip_volatile_fields(&mut val);
            val
        })
        .collect()
}

#[tokio::test]
#[ignore = "Requires isolated seeded PHP & Rust test databases and running servers"]
async fn verify_post_create_database_parity() {
    let cfg = DbParityConfig::from_env();
    let php_pool = PgPool::connect(&cfg.php_db_url).await.unwrap();
    let rust_pool = PgPool::connect(&cfg.rust_db_url).await.unwrap();
    let client = Client::new();

    let payload = serde_json::json!({
        "title": "Parity Test Post",
        "body": "Verifying identical database writes."
    });

    let php_res = send_request(
        &client,
        &format!("{}/api/posts", cfg.php_base),
        Method::POST,
        Some(&payload),
        cfg.bearer_token.as_deref(),
    )
    .await;

    let rust_res = send_request(
        &client,
        &format!("{}/api/posts", cfg.rust_base),
        Method::POST,
        Some(&payload),
        cfg.bearer_token.as_deref(),
    )
    .await;

    assert_eq!(php_res.status(), rust_res.status(), "HTTP status mismatch");

    let php_rows = fetch_table_rows(&php_pool, "posts", "id").await;
    let rust_rows = fetch_table_rows(&rust_pool, "posts", "id").await;

    assert_eq!(
        php_rows, rust_rows,
        "Database table `posts` diverged between PHP and Rust"
    );
}
