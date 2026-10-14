#![allow(dead_code)]

mod adapter;
mod cloud;
mod config;
mod fsm;
mod protocol;
mod server;
mod session;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use crate::adapter::claude_code::ClaudeCodeAdapter;
use crate::cloud::client::CloudClient;
use crate::config::DesktopConfig;
use crate::fsm::approval::ApprovalManager;
use crate::server::http::HttpServer;
use crate::session::tracker::SessionTracker;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Initialize logging without exposing sensitive data
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    info!("=== Kadivox Desktop Core (Phase 04 Prototype) ===");

    // 2. Load configuration
    let config = DesktopConfig::from_env();
    info!("Configuration: installation_id={}", config.installation_id);
    info!("HTTP Hook Receiver will bind to http://{}", config.listen_addr);
    info!("Cloud Relay target: {}", config.cloud_url);
    info!("Approval default timeout: {} ms", config.approval_timeout_ms);

    // 3. Initialize Core Subsystems
    let approval_manager =
        ApprovalManager::new(config.installation_id.clone(), config.approval_timeout_ms);
    let session_tracker = SessionTracker::new();

    // 4. Set up Outbound Cloud Channel
    let (outbound_tx, outbound_rx) = mpsc::channel(100);

    // 5. Initialize Claude Code Adapter
    let adapter = ClaudeCodeAdapter::new(
        config.installation_id.clone(),
        approval_manager.clone(),
        session_tracker.clone(),
        outbound_tx,
    );

    // 6. Initialize Cloud Relay WebSocket Client
    let cloud_client = CloudClient::new(
        config.installation_id.clone(),
        config.cloud_url.clone(),
        config.auth_token.clone(),
        approval_manager.clone(),
    );

    let shutdown_signal = Arc::new(AtomicBool::new(false));

    // Spawn Cloud Relay Client background supervisor
    let cloud_shutdown = shutdown_signal.clone();
    let cloud_handle = tokio::spawn(async move {
        cloud_client.run(outbound_rx, cloud_shutdown).await;
    });

    // 7. Initialize and start Loopback HTTP Server
    let http_server = HttpServer::new(config.listen_addr, adapter);

    let (http_shutdown_tx, http_shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    let http_handle = tokio::spawn(async move {
        if let Err(e) = http_server.run(async { let _ = http_shutdown_rx.await; }).await {
            error!("HTTP server fatal error: {}", e);
        }
    });

    info!("Kadivox Desktop Core running. Waiting for events... (Press Ctrl+C to terminate)");

    // 8. Graceful Shutdown on SIGINT / SIGTERM
    tokio::signal::ctrl_c().await?;
    info!("Shutdown signal received. Initiating graceful shutdown...");

    shutdown_signal.store(true, Ordering::SeqCst);
    let _ = http_shutdown_tx.send(());

    // Fail-closed any pending requests
    approval_manager.shutdown().await;

    let _ = tokio::join!(cloud_handle, http_handle);
    info!("Kadivox Desktop Core stopped cleanly.");

    Ok(())
}
