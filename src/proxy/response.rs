use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

pub fn forbidden(reason: &str) -> Response {
    let body = json!({
        "error": "forbidden",
        "message": reason,
        "proxy": "lameduck"
    });
    (
        StatusCode::FORBIDDEN,
        [
            ("content-type", "application/json"),
            ("x-lameduck-verdict", "DENY"),
        ],
        body.to_string(),
    )
        .into_response()
}

pub fn unauthorized(reason: &str) -> Response {
    let body = json!({
        "error": "unauthorized",
        "message": reason,
        "proxy": "lameduck"
    });
    (
        StatusCode::UNAUTHORIZED,
        [
            ("content-type", "application/json"),
            ("x-lameduck-verdict", "DENY"),
        ],
        body.to_string(),
    )
        .into_response()
}

pub fn internal_error(reason: &str) -> Response {
    let body = json!({
        "error": "internal_server_error",
        "message": reason,
        "proxy": "lameduck"
    });
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [("content-type", "application/json")],
        body.to_string(),
    )
        .into_response()
}
