use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::fsm::approval::ApprovalManager;
use crate::protocol::canonical::compute_action_digest;
use crate::protocol::messages::{
    ApprovalRequestPayload, KadivoxEnvelope, TruncationMetadata,
    MAX_PREVIEW_BYTES, MAX_PREVIEW_LINES, MAX_SUMMARY_CHARS, PROTOCOL_VERSION,
};
use crate::session::tracker::SessionTracker;

/// Claude Code incoming SessionStart hook payload
#[derive(Debug, Clone, Deserialize)]
pub struct ClaudeSessionStartRequest {
    #[serde(default)]
    pub hook_event_name: Option<String>,
    pub session_id: String,
    pub cwd: String,
    #[serde(default)]
    pub transcript_path: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
}

/// Claude Code incoming PermissionRequest hook payload
#[derive(Debug, Clone, Deserialize)]
pub struct ClaudePermissionRequest {
    #[serde(default)]
    pub hook_event_name: Option<String>,
    pub session_id: String,
    pub cwd: String,
    #[serde(default)]
    pub transcript_path: Option<String>,
    pub tool_name: String,
    pub tool_input: serde_json::Value,
    #[serde(default)]
    pub permission_suggestions: Option<Vec<serde_json::Value>>,
}

/// Claude Code incoming SessionEnd hook payload
#[derive(Debug, Clone, Deserialize)]
pub struct ClaudeSessionEndRequest {
    #[serde(default)]
    pub hook_event_name: Option<String>,
    pub session_id: String,
    pub cwd: String,
}

/// Claude Code outgoing response for PermissionRequest hook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeDecisionInner {
    pub behavior: String, // "allow" | "deny"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeHookSpecificOutput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    pub decision: ClaudeDecisionInner,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudePermissionResponse {
    #[serde(rename = "hookSpecificOutput")]
    pub hook_specific_output: ClaudeHookSpecificOutput,
}

impl ClaudePermissionResponse {
    pub fn allow() -> Self {
        Self {
            hook_specific_output: ClaudeHookSpecificOutput {
                hook_event_name: "PermissionRequest".to_string(),
                decision: ClaudeDecisionInner {
                    behavior: "allow".to_string(),
                    message: None,
                },
            },
        }
    }

    pub fn deny(message: impl Into<String>) -> Self {
        Self {
            hook_specific_output: ClaudeHookSpecificOutput {
                hook_event_name: "PermissionRequest".to_string(),
                decision: ClaudeDecisionInner {
                    behavior: "deny".to_string(),
                    message: Some(message.into()),
                },
            },
        }
    }
}

/// Standard status response for non-permission hooks (SessionStart, SessionEnd)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeStatusResponse {
    pub status: String,
}

#[derive(Clone)]
pub struct ClaudeCodeAdapter {
    installation_id: String,
    approval_manager: ApprovalManager,
    session_tracker: SessionTracker,
    outbound_relay_tx: mpsc::Sender<KadivoxEnvelope<ApprovalRequestPayload>>,
}

impl ClaudeCodeAdapter {
    pub fn new(
        installation_id: String,
        approval_manager: ApprovalManager,
        session_tracker: SessionTracker,
        outbound_relay_tx: mpsc::Sender<KadivoxEnvelope<ApprovalRequestPayload>>,
    ) -> Self {
        Self {
            installation_id,
            approval_manager,
            session_tracker,
            outbound_relay_tx,
        }
    }

    /// Handles incoming SessionStart hook event
    pub async fn handle_session_start(
        &self,
        req: ClaudeSessionStartRequest,
    ) -> ClaudeStatusResponse {
        self.session_tracker
            .on_session_start(req.session_id, req.cwd)
            .await;
        ClaudeStatusResponse {
            status: "ok".to_string(),
        }
    }

    /// Handles incoming SessionEnd hook event
    pub async fn handle_session_end(
        &self,
        req: ClaudeSessionEndRequest,
    ) -> ClaudeStatusResponse {
        self.session_tracker.on_session_end(&req.session_id).await;
        self.approval_manager.interrupt_session(&req.session_id).await;
        ClaudeStatusResponse {
            status: "ok".to_string(),
        }
    }

    /// Handles incoming PermissionRequest hook event.
    /// Intercepts the tool call, generates the deterministic action digest,
    /// publishes approval.request to the cloud relay for mobile delivery,
    /// and synchronously blocks until an authorization decision arrives or timeout occurs.
    pub async fn handle_permission_request(
        &self,
        req: ClaudePermissionRequest,
    ) -> ClaudePermissionResponse {
        self.session_tracker.touch_session(&req.session_id).await;

        // 1. Generate unique UUIDv7 request ID
        let request_id = format!("req_{}", Uuid::now_v7());

        // 2. Compute canonical action digest over complete, untruncated action context
        let (action_digest, _canonical_json) = match compute_action_digest(
            &req.tool_name,
            &req.tool_input,
            &req.cwd,
        ) {
            Ok(res) => res,
            Err(e) => {
                error!("Failed to compute canonical action digest: {}", e);
                return ClaudePermissionResponse::deny(
                    "Kadivox: Internal canonicalization failure.",
                );
            }
        };

        info!(
            "Intercepted Claude Code permission request: id={}, session={}, tool={}, digest={}",
            request_id, req.session_id, req.tool_name, action_digest
        );

        // 3. Register with Approval State Machine
        let (rx, expires_at_epoch_ms) = self
            .approval_manager
            .create_pending_request(
                request_id.clone(),
                req.session_id.clone(),
                req.tool_name.clone(),
                action_digest.clone(),
                None,
            )
            .await;

        // 4. Construct bounded preview and summary for remote relay
        let (summary, preview, is_truncated, truncation) =
            self.create_preview_and_summary(&req.tool_name, &req.tool_input);

        let now_epoch_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;

        let approval_payload = ApprovalRequestPayload {
            request_id: request_id.clone(),
            session_id: req.session_id.clone(),
            cwd: req.cwd,
            tool_name: req.tool_name,
            summary,
            tool_input_preview: preview,
            is_truncated,
            truncation,
            action_digest,
            permission_suggestions: req.permission_suggestions,
            expires_at: expires_at_epoch_ms as i64,
        };

        let envelope = KadivoxEnvelope {
            v: PROTOCOL_VERSION.to_string(),
            id: format!("msg_{}", Uuid::now_v7()),
            msg_type: "approval.request".to_string(),
            ts: now_epoch_ms,
            from: self.installation_id.clone(),
            to: "mobile".to_string(),
            payload: approval_payload,
            sig: None,
        };

        // 5. Send to outbound Cloud Relay channel
        if let Err(e) = self.outbound_relay_tx.send(envelope).await {
            warn!("Failed to dispatch approval.request to cloud relay: {}", e);
            // Even if cloud relay is disconnected, we do NOT automatically approve!
        }

        // 6. Await decision from ApprovalManager oneshot channel with timeout
        let timeout_duration = Duration::from_millis(
            expires_at_epoch_ms.saturating_sub(now_epoch_ms as u64),
        );

        match tokio::time::timeout(timeout_duration, rx).await {
            Ok(Ok(decision)) => {
                if decision.allow {
                    info!("Claude Code request {} APPROVED by {}", request_id, decision.resolved_by);
                    ClaudePermissionResponse::allow()
                } else {
                    let msg = decision
                        .message
                        .unwrap_or_else(|| "Kadivox: Action denied by user.".to_string());
                    info!("Claude Code request {} DENIED by {}: {}", request_id, decision.resolved_by, msg);
                    ClaudePermissionResponse::deny(msg)
                }
            }
            Ok(Err(_)) => {
                warn!("Approval channel closed unexpectedly for request {}", request_id);
                ClaudePermissionResponse::deny("Kadivox: Approval channel disconnected.")
            }
            Err(_) => {
                warn!("Approval request {} timed out locally after 90s", request_id);
                self.approval_manager.expire_request(&request_id).await;
                ClaudePermissionResponse::deny(
                    "Kadivox: Approval request expired after 90 seconds.",
                )
            }
        }
    }

    /// Formats bounded summary and preview
    fn create_preview_and_summary(
        &self,
        tool_name: &str,
        tool_input: &serde_json::Value,
    ) -> (String, serde_json::Value, bool, Option<TruncationMetadata>) {
        if tool_name == "Bash" {
            if let Some(cmd) = tool_input.get("command").and_then(|v| v.as_str()) {
                let lines: Vec<&str> = cmd.lines().collect();
                let original_lines = lines.len();
                let original_bytes = cmd.len();

                let is_truncated = original_bytes > MAX_PREVIEW_BYTES || original_lines > MAX_PREVIEW_LINES;

                let summary = if cmd.len() > MAX_SUMMARY_CHARS {
                    format!("{}...", &cmd[..MAX_SUMMARY_CHARS - 3])
                } else {
                    cmd.to_string()
                };

                let preview_cmd = if is_truncated {
                    let preview_lines: Vec<&str> = lines.into_iter().take(MAX_PREVIEW_LINES).collect();
                    let joined = preview_lines.join("\n");
                    if joined.len() > MAX_PREVIEW_BYTES {
                        format!("{}... [TRUNCATED]", &joined[..MAX_PREVIEW_BYTES - 20])
                    } else {
                        format!("{}\n... [TRUNCATED]", joined)
                    }
                } else {
                    cmd.to_string()
                };

                let truncation = if is_truncated {
                    Some(TruncationMetadata {
                        original_size_bytes: original_bytes,
                        preview_size_bytes: preview_cmd.len(),
                        original_lines,
                        preview_lines: preview_cmd.lines().count(),
                    })
                } else {
                    None
                };

                let mut preview_obj = serde_json::Map::new();
                preview_obj.insert("command".to_string(), serde_json::Value::String(preview_cmd));

                return (summary, serde_json::Value::Object(preview_obj), is_truncated, truncation);
            }
        }

        // Generic tool fallback
        let raw_input = tool_input.to_string();
        let summary = format!("{}: {}", tool_name, &raw_input[..raw_input.len().min(MAX_SUMMARY_CHARS)]);
        (summary, tool_input.clone(), false, None)
    }
}
