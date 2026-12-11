use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;
use tokio::sync::{oneshot, Mutex};
use tracing::{debug, info, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalState {
    Pending,
    Approved,
    Denied,
    Expired,
    Cancelled,
    Interrupted,
}

impl std::fmt::Display for ApprovalState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApprovalState::Pending => write!(f, "Pending"),
            ApprovalState::Approved => write!(f, "Approved"),
            ApprovalState::Denied => write!(f, "Denied"),
            ApprovalState::Expired => write!(f, "Expired"),
            ApprovalState::Cancelled => write!(f, "Cancelled"),
            ApprovalState::Interrupted => write!(f, "Interrupted"),
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FsmError {
    #[error("Approval request not found: {0}")]
    RequestNotFound(String),

    #[error("Request already resolved (status: {0})")]
    AlreadyResolved(ApprovalState),

    #[error("Request has expired (expires_at: {0}, current: {1})")]
    Expired(u64, u64),

    #[error("Session ID mismatch: expected {expected}, got {received}")]
    SessionMismatch { expected: String, received: String },

    #[error("Action digest mismatch: expected {expected}, got {received}")]
    DigestMismatch { expected: String, received: String },

    #[error("Remote approval blocked for truncated '{tool_name}' action; review directly on desktop")]
    TruncatedActionBlocked { tool_name: String },

    #[error("Invalid decision behavior: expected 'allow' or 'deny', got {0}")]
    InvalidDecisionBehavior(String),
}

impl FsmError {
    pub fn protocol_error_code(&self) -> &'static str {
        match self {
            FsmError::RequestNotFound(_) => "SESSION_NOT_FOUND",
            FsmError::AlreadyResolved(_) => "REQUEST_ALREADY_RESOLVED",
            FsmError::Expired(_, _) => "REQUEST_EXPIRED",
            FsmError::SessionMismatch { .. } => "SESSION_NOT_FOUND",
            FsmError::DigestMismatch { .. } => "DIGEST_MISMATCH",
            FsmError::TruncatedActionBlocked { .. } => "ACTION_TRUNCATED_BLOCKED",
            FsmError::InvalidDecisionBehavior(_) => "INVALID_MESSAGE",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionResult {
    pub allow: bool,
    pub message: Option<String>,
    pub resolved_by: String,
    pub resolved_at: u64,
}

pub struct PendingApproval {
    pub request_id: String,
    pub session_id: String,
    pub tool_name: String,
    pub action_digest: String,
    pub is_truncated: bool,
    pub created_at: Instant,
    pub expires_at: Instant,
    pub expires_at_epoch_ms: u64,
    pub state: ApprovalState,
    pub decision_sender: Option<oneshot::Sender<DecisionResult>>,
}

#[derive(Clone)]
pub struct ApprovalManager {
    pending: Arc<Mutex<HashMap<String, PendingApproval>>>,
    default_timeout: Duration,
}

impl ApprovalManager {
    pub fn new(default_timeout_ms: u64) -> Self {
        Self {
            pending: Arc::new(Mutex::new(HashMap::new())),
            default_timeout: Duration::from_millis(default_timeout_ms),
        }
    }

    /// Registers a new pending approval request (non-truncated default convenience).
    pub async fn create_pending_request(
        &self,
        request_id: String,
        session_id: String,
        tool_name: String,
        action_digest: String,
        timeout: Option<Duration>,
    ) -> (oneshot::Receiver<DecisionResult>, u64) {
        self.create_pending_request_with_policy(
            request_id,
            session_id,
            tool_name,
            action_digest,
            false,
            timeout,
        )
        .await
    }

    /// Registers a new pending approval request with explicit truncation metadata policy.
    /// Returns a oneshot receiver that will receive the final DecisionResult.
    pub async fn create_pending_request_with_policy(
        &self,
        request_id: String,
        session_id: String,
        tool_name: String,
        action_digest: String,
        is_truncated: bool,
        timeout: Option<Duration>,
    ) -> (oneshot::Receiver<DecisionResult>, u64) {
        let duration = timeout.unwrap_or(self.default_timeout);
        let now = Instant::now();
        let expires_at = now + duration;

        let now_epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let expires_at_epoch_ms = now_epoch_ms + duration.as_millis() as u64;

        let (tx, rx) = oneshot::channel();

        let pending_approval = PendingApproval {
            request_id: request_id.clone(),
            session_id,
            tool_name,
            action_digest,
            is_truncated,
            created_at: now,
            expires_at,
            expires_at_epoch_ms,
            state: ApprovalState::Pending,
            decision_sender: Some(tx),
        };

        let mut lock = self.pending.lock().await;
        // Prune old terminal entries (> 10 minutes old) when map exceeds 256 items
        if lock.len() >= 256 {
            let retention = Duration::from_secs(600);
            lock.retain(|_, entry| {
                entry.state == ApprovalState::Pending
                    || now.saturating_duration_since(entry.created_at) < retention
            });
        }

        lock.insert(request_id.clone(), pending_approval);
        debug!(
            "Registered pending approval request: {} (truncated={})",
            request_id, is_truncated
        );

        (rx, expires_at_epoch_ms)
    }

    /// Resolves an active pending approval request with a validated decision (unacknowledged truncation default).
    pub async fn resolve_decision(
        &self,
        request_id: &str,
        session_id: &str,
        action_digest: &str,
        decision: &str,
        message: Option<String>,
        from_device: &str,
        decision_ts: u64,
    ) -> Result<DecisionResult, FsmError> {
        self.resolve_decision_with_ack(
            request_id,
            session_id,
            action_digest,
            decision,
            message,
            from_device,
            decision_ts,
            false,
        )
        .await
    }

    /// Resolves an active pending approval request with explicit truncation acknowledgment check.
    /// Enforces ADR-017 / SEC-07:
    /// - Remote `allow` on truncated `Bash` actions is strictly prohibited even if acknowledged.
    /// - Remote `allow` on truncated non-`Bash` actions requires `acknowledged_truncation == true`.
    /// - Remote `deny` is always permitted.
    #[allow(clippy::too_many_arguments)]
    pub async fn resolve_decision_with_ack(
        &self,
        request_id: &str,
        session_id: &str,
        action_digest: &str,
        decision: &str,
        message: Option<String>,
        from_device: &str,
        decision_ts: u64,
        acknowledged_truncation: bool,
    ) -> Result<DecisionResult, FsmError> {
        let mut lock = self.pending.lock().await;

        let entry = lock
            .get_mut(request_id)
            .ok_or_else(|| FsmError::RequestNotFound(request_id.to_string()))?;

        // 1. Single-use guard: reject if already resolved
        if entry.state != ApprovalState::Pending {
            warn!(
                "Rejected decision for already resolved request {}: current state={}",
                request_id, entry.state
            );
            return Err(FsmError::AlreadyResolved(entry.state));
        }

        // 2. Expiry guard: reject if expired by local time or decision timestamp
        let now = Instant::now();
        let now_epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        if now >= entry.expires_at || decision_ts > entry.expires_at_epoch_ms {
            entry.state = ApprovalState::Expired;
            if let Some(tx) = entry.decision_sender.take() {
                let _ = tx.send(DecisionResult {
                    allow: false,
                    message: Some("Kadivox: Approval request expired.".to_string()),
                    resolved_by: "system_timeout".to_string(),
                    resolved_at: now_epoch_ms,
                });
            }
            warn!("Rejected decision for expired request {}", request_id);
            return Err(FsmError::Expired(entry.expires_at_epoch_ms, decision_ts));
        }

        // 3. Correlation guard: session_id match
        if entry.session_id != session_id {
            warn!(
                "Session mismatch for request {}: expected {}, got {}",
                request_id, entry.session_id, session_id
            );
            return Err(FsmError::SessionMismatch {
                expected: entry.session_id.clone(),
                received: session_id.to_string(),
            });
        }

        // 4. Integrity guard: action_digest exact match
        if entry.action_digest != action_digest {
            warn!(
                "Action digest mismatch for request {}: expected {}, got {}",
                request_id, entry.action_digest, action_digest
            );
            return Err(FsmError::DigestMismatch {
                expected: entry.action_digest.clone(),
                received: action_digest.to_string(),
            });
        }

        // 5. Behavior validation
        let allow = match decision {
            "allow" => true,
            "deny" => false,
            other => return Err(FsmError::InvalidDecisionBehavior(other.to_string())),
        };

        // 6. ADR-017 / SEC-07 Truncation Concealment Policy guard
        if allow && entry.is_truncated {
            let is_bash = entry.tool_name.eq_ignore_ascii_case("bash");
            if is_bash || !acknowledged_truncation {
                warn!(
                    "Blocked remote allow for truncated '{}' request {} (ack={})",
                    entry.tool_name, request_id, acknowledged_truncation
                );
                return Err(FsmError::TruncatedActionBlocked {
                    tool_name: entry.tool_name.clone(),
                });
            }
        }

        // 7. Transition state atomically
        entry.state = if allow {
            ApprovalState::Approved
        } else {
            ApprovalState::Denied
        };

        let result = DecisionResult {
            allow,
            message: message.clone(),
            resolved_by: from_device.to_string(),
            resolved_at: now_epoch_ms,
        };

        // 8. Dispatch to waiting hook handler
        if let Some(tx) = entry.decision_sender.take() {
            let _ = tx.send(result.clone());
        }

        info!(
            "Resolved request {} -> {} by {}",
            request_id, entry.state, from_device
        );

        Ok(result)
    }

    /// Explicitly expires a request when timeout elapsed locally
    pub async fn expire_request(&self, request_id: &str) -> Option<DecisionResult> {
        let mut lock = self.pending.lock().await;
        if let Some(entry) = lock.get_mut(request_id) {
            if entry.state == ApprovalState::Pending {
                entry.state = ApprovalState::Expired;
                let now_epoch_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as u64;

                let res = DecisionResult {
                    allow: false,
                    message: Some("Kadivox: Approval request expired after timeout.".to_string()),
                    resolved_by: "local_timeout".to_string(),
                    resolved_at: now_epoch_ms,
                };

                if let Some(tx) = entry.decision_sender.take() {
                    let _ = tx.send(res.clone());
                }
                return Some(res);
            }
        }
        None
    }

    /// Cancels or interrupts all pending requests for a specific session.
    /// Returns the request IDs that were transitioned to Interrupted.
    pub async fn interrupt_session(&self, session_id: &str) -> Vec<String> {
        let mut lock = self.pending.lock().await;
        let now_epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let mut interrupted_ids = Vec::new();
        for entry in lock.values_mut() {
            if entry.session_id == session_id && entry.state == ApprovalState::Pending {
                entry.state = ApprovalState::Interrupted;
                interrupted_ids.push(entry.request_id.clone());
                if let Some(tx) = entry.decision_sender.take() {
                    let _ = tx.send(DecisionResult {
                        allow: false,
                        message: Some("Kadivox: Session was interrupted.".to_string()),
                        resolved_by: "session_interrupted".to_string(),
                        resolved_at: now_epoch_ms,
                    });
                }
            }
        }
        interrupted_ids
    }

    /// Clean shutdown: fails closed all pending requests.
    /// Returns `(request_id, session_id)` pairs that were cancelled.
    pub async fn shutdown(&self) -> Vec<(String, String)> {
        let mut lock = self.pending.lock().await;
        let now_epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let mut cancelled = Vec::new();
        for entry in lock.values_mut() {
            if entry.state == ApprovalState::Pending {
                entry.state = ApprovalState::Cancelled;
                cancelled.push((entry.request_id.clone(), entry.session_id.clone()));
                if let Some(tx) = entry.decision_sender.take() {
                    let _ = tx.send(DecisionResult {
                        allow: false,
                        message: Some("Kadivox: Companion service shutting down.".to_string()),
                        resolved_by: "service_shutdown".to_string(),
                        resolved_at: now_epoch_ms,
                    });
                }
            }
        }
        cancelled
    }

    pub async fn get_state(&self, request_id: &str) -> Option<ApprovalState> {
        let lock = self.pending.lock().await;
        lock.get(request_id).map(|e| e.state)
    }

    pub async fn pending_count(&self) -> usize {
        let lock = self.pending.lock().await;
        lock.values().filter(|e| e.state == ApprovalState::Pending).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fsm_allow_lifecycle() {
        let manager = ApprovalManager::new(90_000);
        let (rx, expires_at) = manager
            .create_pending_request(
                "req_001".to_string(),
                "sess_001".to_string(),
                "Bash".to_string(),
                "digest_abc".to_string(),
                None,
            )
            .await;

        assert_eq!(manager.pending_count().await, 1);
        assert_eq!(manager.get_state("req_001").await, Some(ApprovalState::Pending));

        // Resolve allow
        let res = manager
            .resolve_decision(
                "req_001",
                "sess_001",
                "digest_abc",
                "allow",
                None,
                "dev_mobile_001",
                expires_at - 1000,
            )
            .await
            .unwrap();

        assert!(res.allow);
        assert_eq!(manager.get_state("req_001").await, Some(ApprovalState::Approved));
        assert_eq!(manager.pending_count().await, 0);

        let rx_result = rx.await.unwrap();
        assert!(rx_result.allow);
    }

    #[tokio::test]
    async fn test_fsm_rejects_duplicate_decision() {
        let manager = ApprovalManager::new(90_000);
        let (_rx, expires_at) = manager
            .create_pending_request(
                "req_002".to_string(),
                "sess_001".to_string(),
                "Bash".to_string(),
                "digest_abc".to_string(),
                None,
            )
            .await;

        // First resolution succeeds
        let res1 = manager
            .resolve_decision(
                "req_002",
                "sess_001",
                "digest_abc",
                "allow",
                None,
                "dev_mobile_001",
                expires_at - 1000,
            )
            .await;
        assert!(res1.is_ok());

        // Duplicate decision rejected
        let res2 = manager
            .resolve_decision(
                "req_002",
                "sess_001",
                "digest_abc",
                "deny",
                None,
                "dev_mobile_001",
                expires_at - 1000,
            )
            .await;
        assert_eq!(res2, Err(FsmError::AlreadyResolved(ApprovalState::Approved)));
    }

    #[tokio::test]
    async fn test_fsm_rejects_digest_mismatch() {
        let manager = ApprovalManager::new(90_000);
        let (_rx, expires_at) = manager
            .create_pending_request(
                "req_003".to_string(),
                "sess_001".to_string(),
                "Bash".to_string(),
                "digest_correct".to_string(),
                None,
            )
            .await;

        let err = manager
            .resolve_decision(
                "req_003",
                "sess_001",
                "digest_TAMPERED",
                "allow",
                None,
                "dev_mobile_001",
                expires_at - 1000,
            )
            .await
            .unwrap_err();

        assert_eq!(
            err,
            FsmError::DigestMismatch {
                expected: "digest_correct".to_string(),
                received: "digest_TAMPERED".to_string(),
            }
        );
        // Still pending
        assert_eq!(manager.get_state("req_003").await, Some(ApprovalState::Pending));
    }

    #[tokio::test]
    async fn test_fsm_rejects_expired_decision() {
        let manager = ApprovalManager::new(10); // 10ms timeout
        let (rx, expires_at) = manager
            .create_pending_request(
                "req_004".to_string(),
                "sess_001".to_string(),
                "Bash".to_string(),
                "digest_abc".to_string(),
                Some(Duration::from_millis(10)),
            )
            .await;

        tokio::time::sleep(Duration::from_millis(20)).await;

        let err = manager
            .resolve_decision(
                "req_004",
                "sess_001",
                "digest_abc",
                "allow",
                None,
                "dev_mobile_001",
                expires_at + 100, // Late timestamp
            )
            .await
            .unwrap_err();

        match err {
            FsmError::Expired(_, _) => (),
            other => panic!("Expected Expired error, got {:?}", other),
        }

        // Receiver got fail-closed denial
        let rx_res = rx.await.unwrap();
        assert!(!rx_res.allow);
    }

    #[tokio::test]
    async fn test_sec_07_truncated_bash_blocked_even_with_ack() {
        let manager = ApprovalManager::new(90_000);
        let (rx, expires_at) = manager
            .create_pending_request_with_policy(
                "req_trunc_bash".to_string(),
                "sess_001".to_string(),
                "Bash".to_string(),
                "digest_trunc".to_string(),
                true,
                None,
            )
            .await;

        // Even if acknowledged_truncation == true, remote allow on truncated Bash is blocked
        let err = manager
            .resolve_decision_with_ack(
                "req_trunc_bash",
                "sess_001",
                "digest_trunc",
                "allow",
                None,
                "dev_mobile_001",
                expires_at - 1000,
                true,
            )
            .await
            .unwrap_err();

        assert_eq!(
            err,
            FsmError::TruncatedActionBlocked {
                tool_name: "Bash".to_string()
            }
        );
        assert_eq!(err.protocol_error_code(), "ACTION_TRUNCATED_BLOCKED");
        assert_eq!(manager.get_state("req_trunc_bash").await, Some(ApprovalState::Pending));

        // Remote deny on truncated Bash MUST succeed
        let deny_res = manager
            .resolve_decision_with_ack(
                "req_trunc_bash",
                "sess_001",
                "digest_trunc",
                "deny",
                Some("Blocked truncated command".to_string()),
                "dev_mobile_001",
                expires_at - 1000,
                false,
            )
            .await
            .unwrap();

        assert!(!deny_res.allow);
        assert_eq!(manager.get_state("req_trunc_bash").await, Some(ApprovalState::Denied));
        let rx_res = rx.await.unwrap();
        assert!(!rx_res.allow);
    }

    #[tokio::test]
    async fn test_sec_07_truncated_non_bash_requires_explicit_ack() {
        let manager = ApprovalManager::new(90_000);
        let (_rx, expires_at) = manager
            .create_pending_request_with_policy(
                "req_trunc_edit".to_string(),
                "sess_001".to_string(),
                "FileEdit".to_string(),
                "digest_edit".to_string(),
                true,
                None,
            )
            .await;

        // Unacknowledged allow rejected
        let err = manager
            .resolve_decision_with_ack(
                "req_trunc_edit",
                "sess_001",
                "digest_edit",
                "allow",
                None,
                "dev_mobile_001",
                expires_at - 1000,
                false,
            )
            .await
            .unwrap_err();
        assert_eq!(err.protocol_error_code(), "ACTION_TRUNCATED_BLOCKED");

        // Acknowledged allow on non-Bash succeeds
        let ok = manager
            .resolve_decision_with_ack(
                "req_trunc_edit",
                "sess_001",
                "digest_edit",
                "allow",
                None,
                "dev_mobile_001",
                expires_at - 1000,
                true,
            )
            .await
            .unwrap();
        assert!(ok.allow);
    }
}
