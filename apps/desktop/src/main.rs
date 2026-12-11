use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

use kadivox_desktop::adapter::claude_code::ClaudeCodeAdapter;
use kadivox_desktop::cloud::client::CloudClient;
use kadivox_desktop::config::DesktopConfig;
use kadivox_desktop::fsm::approval::ApprovalManager;
use kadivox_desktop::protocol::messages::{
    ApprovalResolvedPayload, KadivoxEnvelope, PROTOCOL_VERSION,
};
use kadivox_desktop::server::http::HttpServer;
use kadivox_desktop::session::tracker::SessionTracker;

async fn wait_for_shutdown_signal() -> Result<&'static str, std::io::Error> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut sigterm = signal(SignalKind::terminate())?;
        tokio::select! {
            res = tokio::signal::ctrl_c() => {
                res?;
                Ok("SIGINT")
            }
            _ = sigterm.recv() => {
                Ok("SIGTERM")
            }
        }
    }

    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c().await?;
        Ok("SIGINT")
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    info!("=== Kadivox Desktop Core ===");

    let config = DesktopConfig::from_env();
    info!("Configuration: installation_id={}", config.installation_id);
    info!(
        "HTTP Hook Receiver will bind to http://{} (T-9 hook secret enabled)",
        config.listen_addr
    );
    if let Some(ref path) = config.hook_secret_file {
        info!(
            "Runtime hook secret persisted with 0600 permissions at {:?}",
            path
        );
    }
    info!("Cloud Relay target: {}", config.cloud_url);
    info!("Approval default timeout: {} ms", config.approval_timeout_ms);

    let approval_manager = ApprovalManager::new(config.approval_timeout_ms);
    let session_tracker = SessionTracker::new();

    let (outbound_tx, outbound_rx) = mpsc::channel(128);
    let shutdown_outbound_tx = outbound_tx.clone();

    let adapter = ClaudeCodeAdapter::new(
        config.installation_id.clone(),
        approval_manager.clone(),
        session_tracker.clone(),
        outbound_tx,
    );

    let cloud_client = CloudClient::new(
        config.installation_id.clone(),
        config.cloud_url.clone(),
        config.auth_token.clone(),
        approval_manager.clone(),
        session_tracker.clone(),
    );

    let shutdown_signal = Arc::new(AtomicBool::new(false));

    let cloud_shutdown = shutdown_signal.clone();
    let cloud_handle = tokio::spawn(async move {
        cloud_client.run(outbound_rx, cloud_shutdown).await;
    });

    let http_server = HttpServer::with_hook_secret(
        config.listen_addr,
        adapter,
        config.hook_secret.clone(),
    );

    let (http_shutdown_tx, http_shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    let http_handle = tokio::spawn(async move {
        if let Err(e) = http_server
            .run(async {
                let _ = http_shutdown_rx.await;
            })
            .await
        {
            error!("HTTP server fatal error: {}", e);
        }
    });

    info!("Kadivox Desktop Core running. Waiting for events... (SIGINT or SIGTERM to stop)");

    let signal_name = wait_for_shutdown_signal().await?;
    info!(
        "{} received. Initiating fail-closed graceful shutdown...",
        signal_name
    );

    let cancelled = approval_manager.shutdown().await;
    let resolved_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    for (request_id, session_id) in cancelled {
        let env = KadivoxEnvelope {
            v: PROTOCOL_VERSION.to_string(),
            id: format!("msg_{}", Uuid::now_v7()),
            msg_type: "approval.resolved".to_string(),
            ts: resolved_at,
            from: config.installation_id.clone(),
            to: "mobile".to_string(),
            payload: ApprovalResolvedPayload {
                request_id,
                session_id,
                status: "cancelled".to_string(),
                resolved_by_device: None,
                resolved_at,
            },
            sig: None,
        };
        if let Ok(generic) = env.to_generic() {
            let _ = shutdown_outbound_tx.try_send(generic);
        }
    }

    shutdown_signal.store(true, Ordering::SeqCst);
    let _ = http_shutdown_tx.send(());

    if let Some(ref path) = config.hook_secret_file {
        let _ = std::fs::remove_file(path);
    }

    let _ = tokio::join!(cloud_handle, http_handle);
    info!("Kadivox Desktop Core stopped cleanly.");

    Ok(())
}
