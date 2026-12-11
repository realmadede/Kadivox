use futures_util::{SinkExt, StreamExt};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::adapter::claude_code::detect_hostname;
use crate::fsm::approval::ApprovalManager;
use crate::protocol::messages::{
    ApprovalDecisionPayload, ApprovalResolvedPayload, DesktopPresencePayload, ErrorResponsePayload,
    GenericEnvelope, HandshakeHelloPayload, HandshakeWelcomePayload, KadivoxEnvelope,
    SessionUpdatePayload, MAX_FRAME_SIZE_BYTES, PROTOCOL_VERSION,
};
use crate::session::tracker::SessionTracker;

fn now_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Clone)]
pub struct CloudClient {
    installation_id: String,
    hostname: Option<String>,
    cloud_url: String,
    auth_token: String,
    approval_manager: ApprovalManager,
    session_tracker: SessionTracker,
}

impl CloudClient {
    pub fn new(
        installation_id: String,
        cloud_url: String,
        auth_token: String,
        approval_manager: ApprovalManager,
        session_tracker: SessionTracker,
    ) -> Self {
        Self {
            installation_id,
            hostname: detect_hostname(),
            cloud_url,
            auth_token,
            approval_manager,
            session_tracker,
        }
    }

    /// Runs the cloud WebSocket client background loop.
    /// Manages outbound connections, backoff retry, and message dispatch.
    pub async fn run(
        self,
        mut outbound_rx: mpsc::Receiver<GenericEnvelope>,
        shutdown_signal: Arc<AtomicBool>,
    ) {
        let mut backoff = Duration::from_secs(1);
        let max_backoff = Duration::from_secs(30);

        info!("Starting Cloud Relay connection supervisor to {}", self.cloud_url);

        while !shutdown_signal.load(Ordering::SeqCst) {
            match self
                .connect_and_process(&mut outbound_rx, &shutdown_signal)
                .await
            {
                Ok(()) => {
                    info!("Cloud connection closed cleanly");
                    backoff = Duration::from_secs(1);
                }
                Err(e) => {
                    warn!(
                        "Cloud relay connection error: {}. Retrying in {:?}...",
                        e, backoff
                    );
                    tokio::time::sleep(backoff).await;
                    backoff = (backoff * 2).min(max_backoff);
                }
            }
        }

        info!("Cloud client supervisor stopped");
    }

    async fn connect_and_process(
        &self,
        outbound_rx: &mut mpsc::Receiver<GenericEnvelope>,
        shutdown_signal: &Arc<AtomicBool>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Prepare HTTP upgrade request with Authorization header
        let mut request = self.cloud_url.as_str().into_client_request()?;
        let headers = request.headers_mut();
        headers.insert(
            "Authorization",
            HeaderValue::from_str(&format!("Bearer {}", self.auth_token))?,
        );
        headers.insert(
            "X-Auth-Token",
            HeaderValue::from_str(&self.auth_token)?,
        );

        debug!("Connecting to Cloud Relay at {}", self.cloud_url);
        let (ws_stream, response) = connect_async(request).await?;
        debug!(
            "WebSocket connection established with Cloud Relay (status: {})",
            response.status()
        );

        let (mut write, mut read) = ws_stream.split();

        // 1. Send Handshake Hello
        let hello = KadivoxEnvelope {
            v: PROTOCOL_VERSION.to_string(),
            id: format!("msg_{}", Uuid::now_v7()),
            msg_type: "handshake.hello".to_string(),
            ts: now_epoch_ms(),
            from: self.installation_id.clone(),
            to: "cloud".to_string(),
            payload: HandshakeHelloPayload {
                supported_versions: vec![PROTOCOL_VERSION.to_string()],
                client_type: "desktop".to_string(),
                client_version: "0.1.0".to_string(),
                platform: std::env::consts::OS.to_string(),
            },
            sig: None,
        };

        write
            .send(Message::Text(serde_json::to_string(&hello)?.into()))
            .await?;

        // 2. Event loop: multiplex incoming WebSocket frames and outbound envelopes
        let mut heartbeat = tokio::time::interval(Duration::from_secs(30));
        heartbeat.tick().await; // consume immediate initial tick

        loop {
            if shutdown_signal.load(Ordering::SeqCst) {
                let _ = self.send_offline_presence(&mut write).await;
                let _ = write.send(Message::Close(None)).await;
                break;
            }

            tokio::select! {
                // Periodic presence heartbeat
                _ = heartbeat.tick() => {
                    if let Err(e) = self.send_online_presence(&mut write).await {
                        warn!("Failed to send presence heartbeat: {}", e);
                    }
                }

                // Outbound envelopes (desktop.presence, session.update, approval.request, approval.resolved)
                Some(envelope) = outbound_rx.recv() => {
                    let json = serde_json::to_string(&envelope)?;
                    if json.len() > MAX_FRAME_SIZE_BYTES {
                        warn!(
                            "Dropped oversized outbound {} frame ({} bytes > {} byte limit)",
                            envelope.msg_type,
                            json.len(),
                            MAX_FRAME_SIZE_BYTES
                        );
                        continue;
                    }
                    debug!("Dispatching {} ({}) to cloud relay", envelope.msg_type, envelope.id);
                    write.send(Message::Text(json.into())).await?;
                }

                // Incoming WebSocket frames from Cloud Relay
                msg_opt = read.next() => {
                    match msg_opt {
                        Some(Ok(Message::Text(text))) => {
                            if text.len() > MAX_FRAME_SIZE_BYTES {
                                warn!(
                                    "Rejected oversized incoming frame ({} bytes > {} byte limit)",
                                    text.len(),
                                    MAX_FRAME_SIZE_BYTES
                                );
                                continue;
                            }
                            if let Err(e) = self.handle_incoming_text(&text, &mut write).await {
                                warn!("Error processing incoming relay message: {}", e);
                            }
                        }
                        Some(Ok(Message::Ping(data))) => {
                            write.send(Message::Pong(data)).await?;
                        }
                        Some(Ok(Message::Close(reason))) => {
                            info!("Cloud relay sent close frame: {:?}", reason);
                            break;
                        }
                        Some(Err(e)) => {
                            return Err(Box::new(e));
                        }
                        None => {
                            info!("Cloud relay connection stream ended");
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }

        Ok(())
    }

    async fn send_online_presence<S>(
        &self,
        write: &mut S,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        S: futures_util::Sink<Message> + Unpin,
        <S as futures_util::Sink<Message>>::Error: std::error::Error + Send + Sync + 'static,
    {
        let active_sessions = self.session_tracker.active_session_count().await;
        let presence = KadivoxEnvelope {
            v: PROTOCOL_VERSION.to_string(),
            id: format!("msg_{}", Uuid::now_v7()),
            msg_type: "desktop.presence".to_string(),
            ts: now_epoch_ms(),
            from: self.installation_id.clone(),
            to: "mobile".to_string(),
            payload: DesktopPresencePayload {
                status: "online".to_string(),
                hostname: self.hostname.clone(),
                keep_awake_enabled: false,
                active_agent_sessions: active_sessions,
            },
            sig: None,
        };
        write
            .send(Message::Text(serde_json::to_string(&presence)?.into()))
            .await?;
        Ok(())
    }

    async fn send_offline_presence<S>(
        &self,
        write: &mut S,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        S: futures_util::Sink<Message> + Unpin,
        <S as futures_util::Sink<Message>>::Error: std::error::Error + Send + Sync + 'static,
    {
        let presence = KadivoxEnvelope {
            v: PROTOCOL_VERSION.to_string(),
            id: format!("msg_{}", Uuid::now_v7()),
            msg_type: "desktop.presence".to_string(),
            ts: now_epoch_ms(),
            from: self.installation_id.clone(),
            to: "mobile".to_string(),
            payload: DesktopPresencePayload {
                status: "offline".to_string(),
                hostname: self.hostname.clone(),
                keep_awake_enabled: false,
                active_agent_sessions: 0,
            },
            sig: None,
        };
        write
            .send(Message::Text(serde_json::to_string(&presence)?.into()))
            .await?;
        Ok(())
    }

    async fn sync_active_sessions<S>(
        &self,
        write: &mut S,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        S: futures_util::Sink<Message> + Unpin,
        <S as futures_util::Sink<Message>>::Error: std::error::Error + Send + Sync + 'static,
    {
        let sessions = self.session_tracker.active_sessions().await;
        for entry in sessions {
            let status = if entry.active_tool.is_some() {
                "waiting_approval"
            } else {
                "idle"
            };
            let env = KadivoxEnvelope {
                v: PROTOCOL_VERSION.to_string(),
                id: format!("msg_{}", Uuid::now_v7()),
                msg_type: "session.update".to_string(),
                ts: now_epoch_ms(),
                from: self.installation_id.clone(),
                to: "mobile".to_string(),
                payload: SessionUpdatePayload {
                    session_id: entry.session_id,
                    agent_type: "claude-code".to_string(),
                    cwd: entry.cwd,
                    status: status.to_string(),
                    last_activity_ts: entry.last_activity_epoch_ms,
                    active_tool: entry.active_tool,
                },
                sig: None,
            };
            write
                .send(Message::Text(serde_json::to_string(&env)?.into()))
                .await?;
        }
        Ok(())
    }

    async fn handle_incoming_text<S>(
        &self,
        text: &str,
        write: &mut S,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        S: futures_util::Sink<Message> + Unpin,
        <S as futures_util::Sink<Message>>::Error: std::error::Error + Send + Sync + 'static,
    {
        let generic: GenericEnvelope = serde_json::from_str(text)?;

        match generic.msg_type.as_str() {
            "handshake.welcome" => {
                let welcome: HandshakeWelcomePayload = serde_json::from_value(generic.payload)?;
                if welcome.selected_version != PROTOCOL_VERSION {
                    return Err(format!(
                        "Unsupported relay protocol version '{}'",
                        welcome.selected_version
                    )
                    .into());
                }
                info!(
                    "Cloud Relay handshake complete: selected_version={}, heartbeat_ms={}",
                    welcome.selected_version, welcome.heartbeat_interval_ms
                );
                // Immediately publish online desktop.presence and synchronize any active sessions
                self.send_online_presence(write).await?;
                self.sync_active_sessions(write).await?;
            }
            "approval.decision" => {
                let decision_payload: ApprovalDecisionPayload =
                    serde_json::from_value(generic.payload)?;

                info!(
                    "Received mobile approval.decision for request {} from {}: decision={}",
                    decision_payload.request_id, generic.from, decision_payload.decision
                );

                match self
                    .approval_manager
                    .resolve_decision_with_ack(
                        &decision_payload.request_id,
                        &decision_payload.session_id,
                        &decision_payload.action_digest,
                        &decision_payload.decision,
                        decision_payload.message,
                        &generic.from,
                        decision_payload.decision_ts as u64,
                        decision_payload.acknowledged_truncation,
                    )
                    .await
                {
                    Ok(result) => {
                        let resolved_envelope = KadivoxEnvelope {
                            v: PROTOCOL_VERSION.to_string(),
                            id: format!("msg_{}", Uuid::now_v7()),
                            msg_type: "approval.resolved".to_string(),
                            ts: now_epoch_ms(),
                            from: self.installation_id.clone(),
                            to: "mobile".to_string(),
                            payload: ApprovalResolvedPayload {
                                request_id: decision_payload.request_id,
                                session_id: decision_payload.session_id,
                                status: if result.allow {
                                    "approved".to_string()
                                } else {
                                    "denied".to_string()
                                },
                                resolved_by_device: Some(result.resolved_by),
                                resolved_at: result.resolved_at as i64,
                            },
                            sig: None,
                        };

                        let resolved_json = serde_json::to_string(&resolved_envelope)?;
                        write.send(Message::Text(resolved_json.into())).await?;
                    }
                    Err(e) => {
                        warn!(
                            "Rejected incoming decision for request {}: {}",
                            decision_payload.request_id, e
                        );
                        let err_envelope = KadivoxEnvelope {
                            v: PROTOCOL_VERSION.to_string(),
                            id: format!("msg_{}", Uuid::now_v7()),
                            msg_type: "error.response".to_string(),
                            ts: now_epoch_ms(),
                            from: self.installation_id.clone(),
                            to: generic.from,
                            payload: ErrorResponsePayload {
                                code: e.protocol_error_code().to_string(),
                                message: e.to_string(),
                                correlation_id: Some(decision_payload.request_id),
                                retryable: false,
                            },
                            sig: None,
                        };
                        let err_json = serde_json::to_string(&err_envelope)?;
                        write.send(Message::Text(err_json.into())).await?;
                    }
                }
            }
            "error.response" => {
                warn!("Received error.response from cloud relay: {}", text);
            }
            other => {
                debug!("Received unhandled message type: {}", other);
            }
        }

        Ok(())
    }
}
