use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{info, warn};

use crate::adapter::claude_code::{
    ClaudeCodeAdapter, ClaudePermissionRequest, ClaudeSessionEndRequest, ClaudeSessionStartRequest,
};

pub const HOOK_SECRET_HEADER: &str = "x-kadivox-hook-secret";

/// Constant-time byte comparison to prevent timing side-channels on local hook authentication (T-9).
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Clone)]
pub struct AppState {
    pub adapter: ClaudeCodeAdapter,
    pub hook_secret: Option<Arc<String>>,
}

pub struct HttpServer {
    listen_addr: SocketAddr,
    router: Router,
}

impl HttpServer {
    /// Creates an HTTP server without mandatory hook secret verification (for isolated parser/limit unit tests).
    pub fn new(listen_addr: SocketAddr, adapter: ClaudeCodeAdapter) -> Self {
        Self::build(listen_addr, adapter, None)
    }

    /// Creates an HTTP server enforcing T-9 shared-secret authentication on all `/hooks/*` endpoints.
    pub fn with_hook_secret(
        listen_addr: SocketAddr,
        adapter: ClaudeCodeAdapter,
        hook_secret: String,
    ) -> Self {
        assert!(
            !hook_secret.trim().is_empty(),
            "Security violation: hook_secret must not be empty when hook authentication is enabled"
        );
        Self::build(listen_addr, adapter, Some(Arc::new(hook_secret)))
    }

    fn build(
        listen_addr: SocketAddr,
        adapter: ClaudeCodeAdapter,
        hook_secret: Option<Arc<String>>,
    ) -> Self {
        // Enforce loopback binding check
        assert!(
            listen_addr.ip().is_loopback(),
            "Security violation: Kadivox HTTP server must bind strictly to a loopback address (127.0.0.1)"
        );

        let state = AppState {
            adapter,
            hook_secret,
        };

        let router = Router::new()
            .route("/health", get(health_handler))
            .route("/hooks/claude/session-start", post(session_start_handler))
            .route("/hooks/session-start", post(session_start_handler))
            .route(
                "/hooks/claude/permission-request",
                post(permission_request_handler),
            )
            .route(
                "/hooks/permission-request",
                post(permission_request_handler),
            )
            .route("/hooks/claude/session-end", post(session_end_handler))
            .route("/hooks/session-end", post(session_end_handler))
            // Limit request body to 64 KiB max
            .layer(DefaultBodyLimit::max(64 * 1024))
            .with_state(state);

        Self {
            listen_addr,
            router,
        }
    }

    /// Runs the HTTP server until shutdown signal triggers
    pub async fn run(
        self,
        shutdown_signal: impl std::future::Future<Output = ()> + Send + 'static,
    ) -> Result<(), std::io::Error> {
        let listener = TcpListener::bind(self.listen_addr).await?;
        info!(
            "Kadivox HTTP Hook Receiver listening on http://{}",
            self.listen_addr
        );

        axum::serve(listener, self.router)
            .with_graceful_shutdown(shutdown_signal)
            .await?;

        info!("Kadivox HTTP Hook Receiver stopped gracefully");
        Ok(())
    }
}

fn verify_hook_auth(state: &AppState, headers: &HeaderMap) -> Result<(), Response> {
    let Some(expected) = state.hook_secret.as_ref() else {
        return Ok(());
    };

    let provided = headers
        .get(HOOK_SECRET_HEADER)
        .and_then(|v| v.to_str().ok())
        .or_else(|| {
            headers
                .get("authorization")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")))
        });

    match provided {
        Some(token) if constant_time_eq(token.trim().as_bytes(), expected.as_bytes()) => Ok(()),
        _ => {
            warn!("Rejected unauthenticated or invalid hook request on loopback receiver");
            Err((
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "error": "AUTH_UNAUTHORIZED_HOOK",
                    "message": "Missing or invalid X-Kadivox-Hook-Secret header."
                })),
            )
                .into_response())
        }
    }
}

async fn health_handler(State(state): State<AppState>) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": "kadivox-desktop",
        "version": "0.1.0",
        "bound_interface": "loopback",
        "hook_auth_required": state.hook_secret.is_some()
    }))
}

async fn session_start_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ClaudeSessionStartRequest>,
) -> Response {
    if let Err(err_resp) = verify_hook_auth(&state, &headers) {
        return err_resp;
    }
    let res = state.adapter.handle_session_start(payload).await;
    (StatusCode::OK, Json(res)).into_response()
}

async fn permission_request_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ClaudePermissionRequest>,
) -> Response {
    if let Err(err_resp) = verify_hook_auth(&state, &headers) {
        return err_resp;
    }
    let res = state.adapter.handle_permission_request(payload).await;
    (StatusCode::OK, Json(res)).into_response()
}

async fn session_end_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ClaudeSessionEndRequest>,
) -> Response {
    if let Err(err_resp) = verify_hook_auth(&state, &headers) {
        return err_resp;
    }
    let res = state.adapter.handle_session_end(payload).await;
    (StatusCode::OK, Json(res)).into_response()
}
