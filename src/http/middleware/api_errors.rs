use laravel::axum::body::{Body, to_bytes};
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

const MAX_ERROR_BODY: usize = 1024 * 1024;

/// Wraps the framework's JSON error bodies in the API's `{ success, message, errors }` envelope.
#[middleware]
pub async fn format_api_errors(request: Request, next: Next) -> Response {
    let response = next.run(request).await;

    if !(response.status().is_client_error() || response.status().is_server_error()) || !is_json(&response) {
        return response;
    }

    let (mut parts, body) = response.into_http().into_parts();
    let status = parts.status;

    let original = match to_bytes(body, MAX_ERROR_BODY).await {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes).unwrap_or(Value::Null),
        Err(_) => Value::Null,
    };

    let mut envelope = match original {
        Value::Object(fields) => fields,
        _ => Map::new(),
    };

    let message = envelope
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| status.canonical_reason().unwrap_or("Error").to_owned());

    // Never show clients internals: server errors and missing-record lookups get a neutral message.
    let message = if status.is_server_error() {
        envelope.clear();
        "Something went wrong on our side. Please try again later.".to_owned()
    } else if message.starts_with("No query results") {
        "The requested resource was not found.".to_owned()
    } else {
        message
    };

    envelope.insert("success".into(), Value::Bool(false));
    envelope.insert("message".into(), Value::String(message));
    envelope.entry("errors").or_insert_with(|| json!({}));

    let body = serde_json::to_vec(&Value::Object(envelope)).unwrap_or_default();
    parts.headers.remove("content-length");

    Response::from_http(laravel::axum::http::Response::from_parts(parts, Body::from(body)))
}

fn is_json(response: &Response) -> bool {
    response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/json"))
}
