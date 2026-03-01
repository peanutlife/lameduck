pub mod response;
pub mod router;
pub mod token_swap;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use http_body_util::BodyExt;
use tracing::{error, info};

use crate::audit::{AuditEntry, AuditLogger};
use crate::jwt::JwtManager;
use crate::policy::{PolicyEvaluator, Verdict};
use crate::vault::TokenStore;

use self::token_swap::TokenSwapper;

#[derive(Clone)]
pub struct AppState {
    pub evaluator: Arc<PolicyEvaluator>,
    pub token_store: Arc<TokenStore>,
    pub jwt_manager: Arc<JwtManager>,
    pub audit_logger: Arc<AuditLogger>,
    pub swapper: Arc<TokenSwapper>,
}

pub fn create_router(state: AppState) -> Router {
    Router::new().fallback(handle_request).with_state(state)
}

pub async fn run_server(state: AppState, addr: SocketAddr) -> anyhow::Result<()> {
    let app = create_router(state);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("Lameduck proxy listening on {}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn handle_request(State(state): State<AppState>, req: Request<Body>) -> Response {
    let start = Instant::now();
    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let query = req.uri().query().map(|q| q.to_string());

    // 1. Extract and validate JWT
    let agent_id = match extract_jwt(&req, &state.jwt_manager) {
        Ok(id) => id,
        Err(resp) => return resp,
    };

    // 2. Resolve route to service.action
    let action = match router::resolve_action(&method, &path) {
        Ok(a) => a,
        Err(_) => {
            log_audit(
                &state.audit_logger,
                &agent_id,
                "unknown",
                "unknown",
                &method,
                &path,
                "DENY",
                "Unknown API route",
                start.elapsed().as_millis() as u64,
                false,
            );
            return response::forbidden("Unknown API route");
        }
    };

    // 3. Evaluate policy
    let decision = state.evaluator.evaluate(&action);
    let latency = start.elapsed().as_millis() as u64;
    let verdict_str = if decision.verdict == Verdict::Allow {
        "ALLOW"
    } else {
        "DENY"
    };

    log_audit(
        &state.audit_logger,
        &agent_id,
        &decision.service,
        &decision.action,
        &method,
        &path,
        verdict_str,
        &decision.reason,
        latency,
        decision.rate_limited,
    );

    // 4. Act on verdict
    match decision.verdict {
        Verdict::Allow => {
            // Read request body
            let content_type = req
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());

            let body_bytes = match req.into_body().collect().await {
                Ok(collected) => collected.to_bytes(),
                Err(e) => {
                    error!("Failed to read request body: {}", e);
                    return response::internal_error("Failed to read request body");
                }
            };

            match state
                .swapper
                .forward_request(
                    &state.token_store,
                    &action,
                    &method,
                    &path,
                    query.as_deref(),
                    body_bytes,
                    content_type.as_deref(),
                )
                .await
            {
                Ok((status, headers, body)) => {
                    let status =
                        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
                    let mut resp = (status, body).into_response();
                    for (name, value) in headers {
                        if let (Ok(name), Ok(value)) = (
                            axum::http::header::HeaderName::from_bytes(name.as_bytes()),
                            axum::http::header::HeaderValue::from_str(&value),
                        ) {
                            resp.headers_mut().insert(name, value);
                        }
                    }
                    resp.headers_mut().insert(
                        "x-lameduck-verdict",
                        "ALLOW".parse().expect("valid header value"),
                    );
                    resp
                }
                Err(e) => {
                    error!("Upstream error: {}", e);
                    response::internal_error(&format!("Upstream error: {}", e))
                }
            }
        }
        Verdict::Deny => response::forbidden(&decision.reason),
    }
}

#[allow(clippy::result_large_err)]
fn extract_jwt(req: &Request<Body>, jwt_manager: &JwtManager) -> Result<String, Response> {
    let auth_header = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| response::unauthorized("Missing Authorization header"))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| response::unauthorized("Invalid Authorization header format"))?;

    jwt_manager
        .extract_agent_id(token)
        .map_err(|e| response::unauthorized(&format!("Invalid JWT: {}", e)))
}

#[allow(clippy::too_many_arguments)]
fn log_audit(
    logger: &AuditLogger,
    agent_id: &str,
    service: &str,
    action: &str,
    method: &str,
    path: &str,
    verdict: &str,
    reason: &str,
    latency_ms: u64,
    rate_limited: bool,
) {
    let entry = AuditEntry {
        timestamp: chrono::Utc::now().to_rfc3339(),
        agent_id: agent_id.to_string(),
        service: service.to_string(),
        action: action.to_string(),
        method: method.to_string(),
        path: path.to_string(),
        verdict: verdict.to_string(),
        reason: reason.to_string(),
        latency_ms,
        rate_limited,
    };
    if let Err(e) = logger.log(&entry) {
        error!("Failed to write audit log: {}", e);
    }
}
