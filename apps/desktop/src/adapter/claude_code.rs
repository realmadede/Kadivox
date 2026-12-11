use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::fsm::approval::ApprovalManager;
use crate::protocol::canonical::compute_action_digest;
use crate::protocol::messages::{
    ApprovalRequestPayload, ApprovalResolvedPayload, DesktopPresencePayload, GenericEnvelope,
    KadivoxEnvelope, SessionUpdatePayload, TruncationMetadata, MAX_PREVIEW_BYTES,
    MAX_PREVIEW_LINES, MAX_SUMMARY_CHARS, PROTOCOL_VERSION,
};
use crate::session::tracker::SessionTracker;

/// Detects workstation hostname safely without extra crate dependencies.
pub fn detect_hostname() -> Option<String> {
    if let Ok(h) = std::env::var("HOSTNAME") {
        let trimmed = h.trim();
        if !trimmed.is_empty() {
            return Some(truncate_utf16_safe(trimmed, 256));
        }
    }
    if let Ok(raw) = std::fs::read_to_string("/etc/hostname") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return Some(truncate_utf16_safe(trimmed, 256));
        }
    }
    None
}

fn now_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

/// Truncates a UTF-8 string strictly on character boundaries while guaranteeing
/// the output length in UTF-16 code units never exceeds `max_utf16_units` (matching JS/Zod `.max()`).
pub fn truncate_utf16_safe(input: &str, max_utf16_units: usize) -> String {
    let total_units: usize = input.chars().map(|c| c.len_utf16()).sum();
    if total_units <= max_utf16_units {
        return input.to_string();
    }

    if max_utf16_units <= 3 {
        let mut out = String::new();
        let mut used = 0;
        for ch in input.chars() {
            let w = ch.len_utf16();
            if used + w > max_utf16_units {
                break;
            }
            out.push(ch);
            used += w;
        }
        return out;
    }

    let budget = max_utf16_units - 3; // reserve 3 units for "..."
    let mut out = String::new();
    let mut used = 0;
    for ch in input.chars() {
        let w = ch.len_utf16();
        if used + w > budget {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push_str("...");
    out
}

/// Truncates preview text safely across UTF-8 character boundaries, enforcing both
/// `max_lines` and `max_bytes` caps without ever panicking on multi-byte sequences.
pub fn truncate_preview_text(
    input: &str,
    max_bytes: usize,
    max_lines: usize,
) -> (String, bool, Option<TruncationMetadata>) {
    let original_bytes = input.len();
    let lines: Vec<&str> = input.lines().collect();
    let original_lines = if input.is_empty() {
        0
    } else {
        lines.len().max(1)
    };

    if original_bytes <= max_bytes && original_lines <= max_lines {
        return (input.to_string(), false, None);
    }

    const SUFFIX_INLINE: &str = "... [TRUNCATED]";
    const SUFFIX_NEWLINE: &str = "\n... [TRUNCATED]";

    let line_capped: String = lines
        .into_iter()
        .take(max_lines)
        .collect::<Vec<&str>>()
        .join("\n");

    let preview_text = if line_capped.len() + SUFFIX_NEWLINE.len() <= max_bytes {
        format!("{}{}", line_capped, SUFFIX_NEWLINE)
    } else {
        let byte_budget = max_bytes.saturating_sub(SUFFIX_INLINE.len());
        let mut safe_end = 0;
        for (idx, ch) in line_capped.char_indices() {
            let next_end = idx + ch.len_utf8();
            if next_end > byte_budget {
                break;
            }
            safe_end = next_end;
        }
        format!("{}{}", &line_capped[..safe_end], SUFFIX_INLINE)
    };

    let preview_size_bytes = preview_text.len();
    let preview_lines = preview_text.lines().count().max(1);

    let metadata = TruncationMetadata {
        original_size_bytes: original_bytes,
        preview_size_bytes,
        original_lines,
        preview_lines,
    };

    (preview_text, true, Some(metadata))
}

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
    hostname: Option<String>,
    approval_manager: ApprovalManager,
    session_tracker: SessionTracker,
    outbound_relay_tx: mpsc::Sender<GenericEnvelope>,
}

impl ClaudeCodeAdapter {
    pub fn new(
        installation_id: String,
        approval_manager: ApprovalManager,
        session_tracker: SessionTracker,
        outbound_relay_tx: mpsc::Sender<GenericEnvelope>,
    ) -> Self {
        Self {
            installation_id,
            hostname: detect_hostname(),
            approval_manager,
            session_tracker,
            outbound_relay_tx,
        }
    }

    async fn dispatch_outbound<T: Serialize>(&self, msg_type: &str, payload: T) {
        let envelope = KadivoxEnvelope {
            v: PROTOCOL_VERSION.to_string(),
            id: format!("msg_{}", Uuid::now_v7()),
            msg_type: msg_type.to_string(),
            ts: now_epoch_ms(),
            from: self.installation_id.clone(),
            to: "mobile".to_string(),
            payload,
            sig: None,
        };

        match envelope.to_generic() {
            Ok(generic) => {
                if let Err(e) = self.outbound_relay_tx.send(generic).await {
                    warn!("Failed to dispatch {} to cloud relay channel: {}", msg_type, e);
                }
            }
            Err(e) => {
                error!("Failed to serialize {} envelope: {}", msg_type, e);
            }
        }
    }

    async fn emit_presence(&self) {
        let active_count = self.session_tracker.active_session_count().await;
        self.dispatch_outbound(
            "desktop.presence",
            DesktopPresencePayload {
                status: "online".to_string(),
                hostname: self.hostname.clone(),
                keep_awake_enabled: false,
                active_agent_sessions: active_count,
            },
        )
        .await;
    }

    async fn emit_session_update(
        &self,
        session_id: String,
        cwd: String,
        status: &str,
        active_tool: Option<String>,
    ) {
        self.dispatch_outbound(
            "session.update",
            SessionUpdatePayload {
                session_id,
                agent_type: "claude-code".to_string(),
                cwd: truncate_utf16_safe(&cwd, 1024),
                status: status.to_string(),
                last_activity_ts: now_epoch_ms(),
                active_tool,
            },
        )
        .await;
    }

    /// Handles incoming SessionStart hook event
    pub async fn handle_session_start(
        &self,
        req: ClaudeSessionStartRequest,
    ) -> ClaudeStatusResponse {
        self.session_tracker
            .on_session_start(req.session_id.clone(), req.cwd.clone())
            .await;

        self.emit_session_update(req.session_id, req.cwd, "idle", None)
            .await;
        self.emit_presence().await;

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
        let interrupted_ids = self.approval_manager.interrupt_session(&req.session_id).await;

        let resolved_at = now_epoch_ms();
        for request_id in interrupted_ids {
            self.dispatch_outbound(
                "approval.resolved",
                ApprovalResolvedPayload {
                    request_id,
                    session_id: req.session_id.clone(),
                    status: "interrupted".to_string(),
                    resolved_by_device: None,
                    resolved_at,
                },
            )
            .await;
        }

        self.emit_session_update(req.session_id, req.cwd, "terminated", None)
            .await;
        self.emit_presence().await;

        ClaudeStatusResponse {
            status: "ok".to_string(),
        }
    }

    /// Handles incoming PermissionRequest hook event.
    /// Intercepts the tool call, generates the deterministic action digest,
    /// publishes session.update + approval.request to the cloud relay for mobile delivery,
    /// and synchronously blocks until an authorization decision arrives or timeout occurs.
    pub async fn handle_permission_request(
        &self,
        req: ClaudePermissionRequest,
    ) -> ClaudePermissionResponse {
        let was_active = self.session_tracker.is_session_active(&req.session_id).await;
        self.session_tracker
            .ensure_active_with_tool(&req.session_id, &req.cwd, Some(req.tool_name.clone()))
            .await;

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

        // 3. Construct bounded preview and summary (UTF-8 safe across all tool types)
        let (summary, preview, is_truncated, truncation) =
            self.create_preview_and_summary(&req.tool_name, &req.tool_input);

        // 4. Register with Approval State Machine (including is_truncated security policy)
        let (rx, expires_at_epoch_ms) = self
            .approval_manager
            .create_pending_request_with_policy(
                request_id.clone(),
                req.session_id.clone(),
                req.tool_name.clone(),
                action_digest.clone(),
                is_truncated,
                None,
            )
            .await;

        // 5. Broadcast session status & presence (if newly discovered session)
        self.emit_session_update(
            req.session_id.clone(),
            req.cwd.clone(),
            "waiting_approval",
            Some(req.tool_name.clone()),
        )
        .await;
        if !was_active {
            self.emit_presence().await;
        }

        let current_epoch_ms = now_epoch_ms();
        let approval_payload = ApprovalRequestPayload {
            request_id: request_id.clone(),
            session_id: req.session_id.clone(),
            cwd: truncate_utf16_safe(&req.cwd, 1024),
            tool_name: truncate_utf16_safe(&req.tool_name, 128),
            summary,
            tool_input_preview: preview,
            is_truncated,
            truncation,
            action_digest,
            permission_suggestions: req.permission_suggestions,
            expires_at: expires_at_epoch_ms as i64,
        };

        // 6. Send approval.request to outbound Cloud Relay channel
        self.dispatch_outbound("approval.request", approval_payload)
            .await;

        // 7. Await decision from ApprovalManager oneshot channel with timeout
        let timeout_duration = Duration::from_millis(
            expires_at_epoch_ms.saturating_sub(current_epoch_ms as u64),
        );

        let response = match tokio::time::timeout(timeout_duration, rx).await {
            Ok(Ok(decision)) => {
                if decision.allow {
                    info!(
                        "Claude Code request {} APPROVED by {}",
                        request_id, decision.resolved_by
                    );
                    ClaudePermissionResponse::allow()
                } else {
                    let msg = decision
                        .message
                        .unwrap_or_else(|| "Kadivox: Action denied by user.".to_string());
                    info!(
                        "Claude Code request {} DENIED by {}: {}",
                        request_id, decision.resolved_by, msg
                    );
                    ClaudePermissionResponse::deny(msg)
                }
            }
            Ok(Err(_)) => {
                warn!(
                    "Approval channel closed unexpectedly for request {}",
                    request_id
                );
                ClaudePermissionResponse::deny("Kadivox: Approval channel disconnected.")
            }
            Err(_) => {
                warn!("Approval request {} timed out locally", request_id);
                if let Some(expired_res) = self.approval_manager.expire_request(&request_id).await {
                    self.dispatch_outbound(
                        "approval.resolved",
                        ApprovalResolvedPayload {
                            request_id: request_id.clone(),
                            session_id: req.session_id.clone(),
                            status: "expired".to_string(),
                            resolved_by_device: None,
                            resolved_at: expired_res.resolved_at as i64,
                        },
                    )
                    .await;
                }
                ClaudePermissionResponse::deny(
                    "Kadivox: Approval request expired after timeout.",
                )
            }
        };

        // 8. Return active session state back to idle if still active
        if let Some(updated_entry) = self.session_tracker.set_active_tool(&req.session_id, None).await {
            self.emit_session_update(updated_entry.session_id, updated_entry.cwd, "idle", None)
                .await;
        }

        response
    }

    /// Formats bounded summary and preview safely across UTF-8 character boundaries
    /// for BOTH Bash and non-Bash tools, guaranteeing preview payloads remain <= 4 KiB.
    pub fn create_preview_and_summary(
        &self,
        tool_name: &str,
        tool_input: &serde_json::Value,
    ) -> (String, serde_json::Value, bool, Option<TruncationMetadata>) {
        if tool_name.eq_ignore_ascii_case("bash") {
            if let Some(cmd) = tool_input.get("command").and_then(|v| v.as_str()) {
                let summary = truncate_utf16_safe(cmd, MAX_SUMMARY_CHARS);
                let (preview_cmd, is_truncated, truncation) =
                    truncate_preview_text(cmd, MAX_PREVIEW_BYTES, MAX_PREVIEW_LINES);

                let mut preview_obj = serde_json::Map::new();
                preview_obj.insert("command".to_string(), serde_json::Value::String(preview_cmd));
                if let Some(desc) = tool_input.get("description").and_then(|v| v.as_str()) {
                    preview_obj.insert(
                        "description".to_string(),
                        serde_json::Value::String(truncate_utf16_safe(desc, MAX_SUMMARY_CHARS)),
                    );
                }

                return (
                    summary,
                    serde_json::Value::Object(preview_obj),
                    is_truncated,
                    truncation,
                );
            }
        }

        // Universal bounded fallback for all non-Bash tools (FileEdit, Write, MultiEdit, etc.)
        let compact_raw = tool_input.to_string();
        let summary_raw = format!("{}: {}", tool_name, compact_raw);
        let summary = truncate_utf16_safe(&summary_raw, MAX_SUMMARY_CHARS);

        let pretty_raw =
            serde_json::to_string_pretty(tool_input).unwrap_or_else(|_| compact_raw.clone());
        let (bounded_text, is_truncated, truncation) =
            truncate_preview_text(&pretty_raw, MAX_PREVIEW_BYTES, MAX_PREVIEW_LINES);

        if !is_truncated {
            if let serde_json::Value::Object(_) = tool_input {
                return (summary, tool_input.clone(), false, None);
            }
        }

        let mut preview_obj = serde_json::Map::new();
        preview_obj.insert(
            "preview".to_string(),
            serde_json::Value::String(bounded_text),
        );
        if let Some(file_path) = tool_input.get("file_path").and_then(|v| v.as_str()) {
            preview_obj.insert(
                "file_path".to_string(),
                serde_json::Value::String(truncate_utf16_safe(file_path, 512)),
            );
        }

        (
            summary,
            serde_json::Value::Object(preview_obj),
            is_truncated,
            truncation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_utf8_multibyte_truncation_never_panics() {
        // Construct strings with 3-byte ('—') and 4-byte ('🚀') UTF-8 characters straddling every boundary
        let emoji_cmd = "echo 🚀🚀🚀 ".repeat(600); // > 7 KiB with 4-byte codepoints
        let (summary, preview, is_truncated, meta) = {
            let mgr = ApprovalManager::new(90_000);
            let trk = SessionTracker::new();
            let (tx, _rx) = mpsc::channel(4);
            let adapter = ClaudeCodeAdapter::new("inst_A".to_string(), mgr, trk, tx);
            adapter.create_preview_and_summary(
                "Bash",
                &serde_json::json!({ "command": emoji_cmd }),
            )
        };

        assert!(is_truncated);
        assert!(summary.encode_utf16().count() <= MAX_SUMMARY_CHARS);
        let preview_cmd = preview["command"].as_str().unwrap();
        assert!(preview_cmd.len() <= MAX_PREVIEW_BYTES);
        assert!(meta.unwrap().original_size_bytes > MAX_PREVIEW_BYTES);
    }

    #[test]
    fn test_large_non_bash_tool_payload_is_bounded_below_frame_limit() {
        let mgr = ApprovalManager::new(90_000);
        let trk = SessionTracker::new();
        let (tx, _rx) = mpsc::channel(4);
        let adapter = ClaudeCodeAdapter::new("inst_A".to_string(), mgr, trk, tx);

        // 100 KiB Write payload with multi-byte characters
        let huge_content = "fn main() { println!(\"héllo — 🚀\"); }\n".repeat(3000);
        assert!(huge_content.len() > 100 * 1024);

        let (summary, preview, is_truncated, meta) = adapter.create_preview_and_summary(
            "Write",
            &serde_json::json!({
                "file_path": "src/main.rs",
                "content": huge_content,
            }),
        );

        assert!(is_truncated);
        assert!(summary.encode_utf16().count() <= MAX_SUMMARY_CHARS);
        let serialized_preview = serde_json::to_string(&preview).unwrap();
        assert!(
            serialized_preview.len() < 6 * 1024,
            "Preview JSON must remain small (< 6 KiB), got {} bytes",
            serialized_preview.len()
        );
        let meta = meta.unwrap();
        assert!(meta.original_size_bytes > 100 * 1024);
        assert!(meta.preview_size_bytes <= MAX_PREVIEW_BYTES);
    }
}
