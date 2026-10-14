use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;

use crate::adapter::claude_code::{
    ClaudeCodeAdapter, ClaudePermissionRequest,
    ClaudeSessionEndRequest, ClaudeSessionStartRequest,
};

#[derive(Clone)]
pub struct AppState {
    pub adapter: ClaudeCodeAdapter,
}

pub struct HttpServer {
    listen_addr: SocketAddr,
    router: Router,
}

impl HttpServer {
    pub fn new(listen_addr: SocketAddr, adapter: ClaudeCodeAdapter) -> Self {
        // Enforce loopback binding check
        assert!(
            listen_addr.ip().is_loopback(),
            "Security violation: Kadivox HTTP server must bind strictly to a loopback address (127.0.0.1)"
        );

        let state = AppState { adapter };

        let router = Router::new()
            .route("/health", get(health_handler))
            .route(
                "/hooks/claude/session-start",
                post(session_start_handler),
            )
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
        info!("Kadivox HTTP Hook Receiver listening on http://{}", self.listen_addr);

        axum::serve(listener, self.router)
            .with_graceful_shutdown(shutdown_signal)
            .await?;

        info!("Kadivox HTTP Hook Receiver stopped gracefully");
        Ok(())
    }
}

async fn health_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": "kadivox-desktop",
        "version": "0.1.0",
        "bound_interface": "loopback"
    }))
}

async fn session_start_handler(
    State(state): State<AppState>,
    Json(payload): Json<ClaudeSessionStartRequest>,
) -> impl IntoResponse {
    let res = state.adapter.handle_session_start(payload).await;
    (StatusCode::OK, Json(res))
}

async fn permission_request_handler(
    State(state): State<AppState>,
    Json(payload): Json<ClaudePermissionRequest>,
) -> impl IntoResponse {
    let res = state.adapter.handle_permission_request(payload).await;
    (StatusCode::OK, Json(res))
}

async fn session_end_handler(
    State(state): State<AppState>,
    Json(payload): Json<ClaudeSessionEndRequest>,
) -> impl IntoResponse {
    let res = state.adapter.handle_session_end(payload).await;
    (StatusCode::OK, Json(res))
}
