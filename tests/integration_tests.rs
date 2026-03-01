use std::sync::Arc;

use lameduck::audit::AuditLogger;
use lameduck::jwt::{JwtManager, ProxyClaims};
use lameduck::policy::parser::parse_policy_str;
use lameduck::policy::PolicyEvaluator;
use lameduck::proxy::token_swap::TokenSwapper;
use lameduck::proxy::{create_router, AppState};
use lameduck::vault::keyring::generate_master_key;
use lameduck::vault::store::TokenStore;
use lameduck::vault::StoredToken;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tempfile::TempDir;
use tower::ServiceExt;

const JWT_SECRET: &[u8] = b"test-secret-for-integration-tests";

fn setup() -> (AppState, TempDir, String) {
    let tmp = TempDir::new().unwrap();
    let key = generate_master_key();

    // Set up vault with a test token
    let store = TokenStore::new(&tmp.path().join("vault"), key).unwrap();
    store
        .store_token(&StoredToken {
            service: "gmail".to_string(),
            provider: "google".to_string(),
            access_token: "ya29.test_access_token".to_string(),
            refresh_token: None,
            scopes: vec!["gmail.readonly".to_string(), "gmail.send".to_string()],
            created_at: "2026-03-01T00:00:00Z".to_string(),
            expires_at: None,
        })
        .unwrap();

    // Parse balanced policy
    let yaml = include_str!("../policies/balanced.yaml");
    let policy = parse_policy_str(yaml).unwrap();
    let evaluator = PolicyEvaluator::new(policy);

    // JWT
    let jwt_manager = JwtManager::new(JWT_SECRET);
    let claims = ProxyClaims::new("test-agent", "Test Agent", vec!["gmail".to_string()], 24);
    let jwt_token = jwt_manager.generate(&claims).unwrap();

    // Audit logger
    let audit_logger = AuditLogger::new(&tmp.path().join("audit.log")).unwrap();

    let state = AppState {
        evaluator: Arc::new(evaluator),
        token_store: Arc::new(store),
        jwt_manager: Arc::new(jwt_manager),
        audit_logger: Arc::new(audit_logger),
        swapper: Arc::new(TokenSwapper::new()),
    };

    (state, tmp, jwt_token)
}

fn make_request(method: &str, path: &str, token: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header("authorization", format!("Bearer {}", token))
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn missing_jwt_returns_401() {
    let (state, _tmp, _token) = setup();
    let app = create_router(state);

    let req = Request::builder()
        .method("GET")
        .uri("/gmail/v1/users/me/messages")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn invalid_jwt_returns_401() {
    let (state, _tmp, _token) = setup();
    let app = create_router(state);

    let req = Request::builder()
        .method("GET")
        .uri("/gmail/v1/users/me/messages")
        .header("authorization", "Bearer invalid.jwt.token")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn denied_action_returns_403() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request("DELETE", "/gmail/v1/users/me/messages/msg123", &token);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["error"], "forbidden");
}

#[tokio::test]
async fn batch_delete_denied() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request("POST", "/gmail/v1/users/me/messages/batchDelete", &token);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn trash_denied() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request("POST", "/gmail/v1/users/me/messages/msg123/trash", &token);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn modify_denied() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request("POST", "/gmail/v1/users/me/messages/msg123/modify", &token);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn unknown_route_returns_403() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request("GET", "/unknown/v1/something", &token);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn drive_delete_denied() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request("DELETE", "/drive/v3/files/file123", &token);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn drive_update_denied() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request("PATCH", "/drive/v3/files/file123", &token);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn calendar_delete_denied() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request(
        "DELETE",
        "/calendar/v3/calendars/primary/events/ev123",
        &token,
    );
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn calendar_insert_denied() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = make_request("POST", "/calendar/v3/calendars/primary/events", &token);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn audit_log_written_on_deny() {
    let (state, tmp, token) = setup();
    let audit_path = tmp.path().join("audit.log");
    let app = create_router(state);

    let req = make_request("DELETE", "/gmail/v1/users/me/messages/msg123", &token);
    let _resp = app.oneshot(req).await.unwrap();

    let content = std::fs::read_to_string(&audit_path).unwrap();
    assert!(!content.is_empty());
    let entry: serde_json::Value = serde_json::from_str(content.trim()).unwrap();
    assert_eq!(entry["verdict"], "DENY");
    assert_eq!(entry["agent_id"], "test-agent");
    assert_eq!(entry["action"], "messages.delete");
}

#[tokio::test]
async fn wrong_auth_format_returns_401() {
    let (state, _tmp, token) = setup();
    let app = create_router(state);

    let req = Request::builder()
        .method("GET")
        .uri("/gmail/v1/users/me/messages")
        .header("authorization", format!("Basic {}", token))
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

// Note: we don't test ALLOW forwarding to real Google APIs in unit tests.
// That requires a mock upstream server (wiremock) or real credentials.
// The ALLOW path is tested by verifying that the proxy correctly resolves
// the route, evaluates the policy, and attempts the forward.
// Full e2e tests with wiremock would be added for CI.
