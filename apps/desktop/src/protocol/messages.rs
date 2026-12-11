use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: &str = "1";
pub const MAX_FRAME_SIZE_BYTES: usize = 65_536; // 64 KiB
pub const MAX_SUMMARY_CHARS: usize = 256;
pub const MAX_PREVIEW_BYTES: usize = 4_096; // 4 KiB
pub const MAX_PREVIEW_LINES: usize = 50;
pub const DEFAULT_APPROVAL_TIMEOUT_MS: u64 = 90_000; // 90 seconds consistent default

/// Base Kadivox envelope schema per Protocol v1 specification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct KadivoxEnvelope<T> {
    pub v: String,
    pub id: String,
    #[serde(rename = "type")]
    pub msg_type: String,
    pub ts: i64,
    pub from: String,
    pub to: String,
    pub payload: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sig: Option<String>,
}

impl<T: Serialize> KadivoxEnvelope<T> {
    pub fn to_generic(&self) -> Result<GenericEnvelope, serde_json::Error> {
        Ok(GenericEnvelope {
            v: self.v.clone(),
            id: self.id.clone(),
            msg_type: self.msg_type.clone(),
            ts: self.ts,
            from: self.from.clone(),
            to: self.to.clone(),
            payload: serde_json::to_value(&self.payload)?,
            sig: self.sig.clone(),
        })
    }
}

/// handshake.hello payload
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HandshakeHelloPayload {
    pub supported_versions: Vec<String>,
    pub client_type: String,
    pub client_version: String,
    pub platform: String,
}

/// handshake.welcome payload
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HandshakeWelcomePayload {
    pub heartbeat_interval_ms: u64,
    pub selected_version: String,
}

/// desktop.presence payload
/// Desktop -> Cloud Relay -> Mobile
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DesktopPresencePayload {
    pub status: String, // "online" | "offline" | "away"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    pub keep_awake_enabled: bool,
    pub active_agent_sessions: usize,
}

/// session.update payload
/// Desktop -> Cloud Relay -> Mobile
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionUpdatePayload {
    pub session_id: String,
    pub agent_type: String,
    pub cwd: String,
    pub status: String, // "startup" | "idle" | "busy" | "waiting_approval" | "terminated"
    pub last_activity_ts: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_tool: Option<String>,
}

/// Truncation metadata for preview bounding
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TruncationMetadata {
    pub original_size_bytes: usize,
    pub preview_size_bytes: usize,
    pub original_lines: usize,
    pub preview_lines: usize,
}

/// approval.request payload
/// Desktop -> Cloud Relay -> Mobile
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApprovalRequestPayload {
    pub request_id: String,
    pub session_id: String,
    pub cwd: String,
    pub tool_name: String,
    pub summary: String,
    pub tool_input_preview: serde_json::Value,
    #[serde(default)]
    pub is_truncated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncation: Option<TruncationMetadata>,
    pub action_digest: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_suggestions: Option<Vec<serde_json::Value>>,
    pub expires_at: i64,
}

/// approval.decision payload
/// Mobile -> Cloud Relay -> Desktop
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApprovalDecisionPayload {
    pub request_id: String,
    pub session_id: String,
    pub action_digest: String,
    pub decision: String, // "allow" | "deny"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default)]
    pub acknowledged_truncation: bool,
    pub decision_ts: i64,
}

/// approval.resolved payload
/// Desktop -> Cloud Relay -> Mobile
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApprovalResolvedPayload {
    pub request_id: String,
    pub session_id: String,
    pub status: String, // "approved" | "denied" | "expired" | "cancelled" | "interrupted"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_by_device: Option<String>,
    pub resolved_at: i64,
}

/// error.response payload
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ErrorResponsePayload {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(default)]
    pub retryable: bool,
}

/// Untyped or generic envelope for uniform outbound/inbound framing
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GenericEnvelope {
    pub v: String,
    pub id: String,
    #[serde(rename = "type")]
    pub msg_type: String,
    pub ts: i64,
    pub from: String,
    pub to: String,
    pub payload: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sig: Option<String>,
}
