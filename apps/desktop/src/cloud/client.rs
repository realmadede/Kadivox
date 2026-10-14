use futures_util::{SinkExt, StreamExt};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::fsm::approval::ApprovalManager;
use crate::protocol::messages::{
    ApprovalDecisionPayload, ApprovalRequestPayload, ApprovalResolvedPayload, GenericEnvelope,
    HandshakeHelloPayload, KadivoxEnvelope, PROTOCOL_VERSION,
};

#[derive(Clone)]
pub struct CloudClient {
    installation_id: String,
    cloud_url: String,
    auth_token: String,
    approval_manager: ApprovalManager,
    is_connected: Arc<AtomicBool>,
}

impl CloudClient {
    pub fn new(
        installation_id: String,
        cloud_url: String,
        auth_token: String,
        approval_manager: ApprovalManager,
    ) -> Self {
        Self {
            installation_id,
            cloud_url,
            auth_token,
            approval_manager,
            is_connected: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.is_connected.load(Ordering::SeqCst)
    }

    /// Runs the cloud WebSocket client background loop.
    /// Manages outbound connections, backoff retry, and message dispatch.
    pub async fn run(
        self,
        mut outbound_rx: mpsc::Receiver<KadivoxEnvelope<ApprovalRequestPayload>>,
        shutdown_signal: Arc<AtomicBool>,
    ) {
        let mut backoff = Duration::from_secs(1);
        let max_backoff = Duration::from_secs(30);

        info!("Starting Cloud Relay connection supervisor to {}", self.cloud_url);

        while !shutdown_signal.load(Ordering::SeqCst) {
            match self.connect_and_process(&mut outbound_rx, &shutdown_signal).await {
                Ok(()) => {
                    info!("Cloud connection closed cleanly");
                    backoff = Duration::from_secs(1);
                }
                Err(e) => {
                    self.is_connected.store(false, Ordering::SeqCst);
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
        outbound_rx: &mut mpsc::Receiver<KadivoxEnvelope<ApprovalRequestPayload>>,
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
        self.is_connected.store(true, Ordering::SeqCst);

        let (mut write, mut read) = ws_stream.split();

        // 1. Send Handshake Hello
        let now_epoch_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;

        let hello = KadivoxEnvelope {
            v: PROTOCOL_VERSION.to_string(),
            id: format!("msg_{}", Uuid::now_v7()),
            msg_type: "handshake.hello".to_string(),
            ts: now_epoch_ms,
            from: self.installation_id.clone(),
            to: "cloud".to_string(),
            payload: HandshakeHelloPayload {
                supported_versions: vec![PROTOCOL_VERSION.to_string()],
                client_type: "desktop".to_string(),
                client_version: "0.1.0".to_string(),
                platform: "linux-x86_64".to_string(),
            },
            sig: None,
        };

        let hello_json = serde_json::to_string(&hello)?;
        write.send(Message::Text(hello_json.into())).await?;

        // 2. Event loop: multiplex incoming WebSocket frames and outbound approval requests
        loop {
            if shutdown_signal.load(Ordering::SeqCst) {
                let _ = write.send(Message::Close(None)).await;
                break;
            }

            tokio::select! {
                // Outbound approval requests to relay to mobile
                Some(req_envelope) = outbound_rx.recv() => {
                    let json = serde_json::to_string(&req_envelope)?;
                    debug!("Dispatching approval.request {} to cloud relay", req_envelope.payload.request_id);
                    write.send(Message::Text(json.into())).await?;
                }

                // Incoming WebSocket frames from Cloud Relay
                msg_opt = read.next() => {
                    match msg_opt {
                        Some(Ok(Message::Text(text))) => {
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

        self.is_connected.store(false, Ordering::SeqCst);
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
                info!("Cloud Relay handshake complete: selected_version={}", generic.v);
            }
            "approval.decision" => {
                let decision_payload: ApprovalDecisionPayload =
                    serde_json::from_value(generic.payload)?;

                info!(
                    "Received mobile approval.decision for request {} from {}: decision={}",
                    decision_payload.request_id, generic.from, decision_payload.decision
                );

                // Pass to Approval State Machine
                match self
                    .approval_manager
                    .resolve_decision(
                        &decision_payload.request_id,
                        &decision_payload.session_id,
                        &decision_payload.action_digest,
                        &decision_payload.decision,
                        decision_payload.message,
                        &generic.from,
                        decision_payload.decision_ts as u64,
                    )
                    .await
                {
                    Ok(result) => {
                        // Broadcast approval.resolved back to relay so all paired devices sync
                        let now_epoch_ms = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_millis() as i64;

                        let resolved_envelope = KadivoxEnvelope {
                            v: PROTOCOL_VERSION.to_string(),
                            id: format!("msg_{}", Uuid::now_v7()),
                            msg_type: "approval.resolved".to_string(),
                            ts: now_epoch_ms,
                            from: self.installation_id.clone(),
                            to: "mobile".to_string(),
                            payload: ApprovalResolvedPayload {
                                request_id: decision_payload.request_id,
                                session_id: decision_payload.session_id,
                                status: if result.allow { "approved".to_string() } else { "denied".to_string() },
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
