use reqwest::{Client, Method};
use serde_json::Value;
use std::env;

const VOLATILE_KEYS: &[&str] = &["created_at", "updated_at", "version", "csrf_token"];

struct ParityConfig {
    php_base: String,
    rust_base: String,
    bearer_token: Option<String>,
}

impl ParityConfig {
    fn from_env() -> Self {
        Self {
            php_base: env::var("LEGACY_PHP_URL").unwrap_or_else(|_| "[http://127.0.0.1:8000](http://127.0.0.1:8000)".into()),
            rust_base: env::var("RUST_APP_URL").unwrap_or_else(|_| "[http://127.0.0.1:3000](http://127.0.0.1:3000)".into()),
            bearer_token: env::var("PARITY_BEARER_TOKEN").ok(),
        }
    }
}

/// Recursively removes volatile keys (timestamps, asset versions) before comparing JSON.
fn strip_volatile(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for key in VOLATILE_KEYS {
                map.remove(*key);
            }
            for v in map.values_mut() {
                strip_volatile(v);
            }
        }
        Value::Array(items) => {
            for item in items {
                strip_volatile(item);
            }
        }
        _ => {}
    }
}

async fn assert_parity(
    cfg: &ParityConfig,
    method: Method,
    path: &str,
    body: Option<&Value>,
    inertia: bool,
) {
    let client = Client::new();
    let php_url = format!("{}{}", cfg.php_base, path);
    let rust_url = format!("{}{}", cfg.rust_base, path);

    let build_req = |url: &str| {
        let mut req = client
            .request(method.clone(), url)
            .header("Accept", "application/json");

        if inertia {
            req = req.header("X-Inertia", "true");
        }
        if let Some(ref token) = cfg.bearer_token {
            req = req.bearer_auth(token);
        }
        if let Some(payload) = body {
            req = req.json(payload);
        }
        req
    };

    let php_res = build_req(&php_url)
        .send()
        .await
        .expect("Failed to reach legacy PHP server");
    let rust_res = build_req(&rust_url)
        .send()
        .await
        .expect("Failed to reach Laravel Rust server");

    assert_eq!(
        php_res.status(),
        rust_res.status(),
        "HTTP status mismatch for {} {}",
        method,
        path
    );

    let mut php_json: Value = php_res.json().await.expect("Invalid JSON from PHP");
    let mut rust_json: Value = rust_res.json().await.expect("Invalid JSON from Rust");

    strip_volatile(&mut php_json);
    strip_volatile(&mut rust_json);

    assert_eq!(
        php_json, rust_json,
        "Payload mismatch for {} {}",
        method, path
    );
}

#[tokio::test]
#[ignore = "Requires running PHP (LEGACY_PHP_URL) and Rust (RUST_APP_URL) servers"]
async fn verify_api_read_parity() {
    let cfg = ParityConfig::from_env();
    assert_parity(&cfg, Method::GET, "/api/posts", None, false).await;
    assert_parity(&cfg, Method::GET, "/api/posts/1", None, false).await;
}

#[tokio::test]
#[ignore = "Requires running PHP and Rust servers"]
async fn verify_inertia_page_parity() {
    let cfg = ParityConfig::from_env();
    assert_parity(&cfg, Method::GET, "/posts", None, true).await;
}

#[tokio::test]
#[ignore = "Requires isolated seeded test databases for write/validation checks"]
async fn verify_validation_error_parity() {
    let cfg = ParityConfig::from_env();
    let invalid_payload = serde_json::json!({ "title": "", "body": "" });
    assert_parity(&cfg, Method::POST, "/api/posts", Some(&invalid_payload), false).await;
}
