use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{oneshot, Mutex};
use thiserror::Error;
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

    #[error("Invalid decision behavior: expected 'allow' or 'deny', got {0}")]
    InvalidDecisionBehavior(String),

    #[error("Unauthorized decision source: {0}")]
    UnauthorizedSource(String),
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
    pub created_at: Instant,
    pub expires_at: Instant,
    pub expires_at_epoch_ms: u64,
    pub state: ApprovalState,
    pub decision_sender: Option<oneshot::Sender<DecisionResult>>,
}

#[derive(Clone)]
pub struct ApprovalManager {
    installation_id: String,
    pending: Arc<Mutex<HashMap<String, PendingApproval>>>,
    default_timeout: Duration,
}

impl ApprovalManager {
    pub fn new(installation_id: String, default_timeout_ms: u64) -> Self {
        Self {
            installation_id,
            pending: Arc::new(Mutex::new(HashMap::new())),
            default_timeout: Duration::from_millis(default_timeout_ms),
        }
    }

    /// Registers a new pending approval request.
    /// Returns a oneshot receiver that will receive the final DecisionResult.
    pub async fn create_pending_request(
        &self,
        request_id: String,
        session_id: String,
        tool_name: String,
        action_digest: String,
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
            created_at: now,
            expires_at,
            expires_at_epoch_ms,
            state: ApprovalState::Pending,
            decision_sender: Some(tx),
        };

        let mut lock = self.pending.lock().await;
        lock.insert(request_id.clone(), pending_approval);
        debug!("Registered pending approval request: {}", request_id);

        (rx, expires_at_epoch_ms)
    }

    /// Resolves an active pending approval request with a validated decision.
    /// Performs strict state machine checks:
    /// - Checks request exists
    /// - Checks state is currently Pending (rejects duplicate decisions or replay attempts)
    /// - Checks request has not expired
    /// - Checks session_id and action_digest exact matches
    /// - Atomically transitions state and delivers decision to waiting hook receiver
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

        // 6. Transition state atomically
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

        // 7. Dispatch to waiting hook handler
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

    /// Cancels or interrupts all pending requests for a specific session
    pub async fn interrupt_session(&self, session_id: &str) {
        let mut lock = self.pending.lock().await;
        let now_epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        for entry in lock.values_mut() {
            if entry.session_id == session_id && entry.state == ApprovalState::Pending {
                entry.state = ApprovalState::Interrupted;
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
    }

    /// Clean shutdown: fails closed all pending requests
    pub async fn shutdown(&self) {
        let mut lock = self.pending.lock().await;
        let now_epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        for entry in lock.values_mut() {
            if entry.state == ApprovalState::Pending {
                entry.state = ApprovalState::Cancelled;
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
        let manager = ApprovalManager::new("inst_A".to_string(), 90_000);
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
        let manager = ApprovalManager::new("inst_A".to_string(), 90_000);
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
        let res1 = manager.resolve_decision(
            "req_002",
            "sess_001",
            "digest_abc",
            "allow",
            None,
            "dev_mobile_001",
            expires_at - 1000,
        ).await;
        assert!(res1.is_ok());

        // Duplicate decision rejected
        let res2 = manager.resolve_decision(
            "req_002",
            "sess_001",
            "digest_abc",
            "deny",
            None,
            "dev_mobile_001",
            expires_at - 1000,
        ).await;
        assert_eq!(res2, Err(FsmError::AlreadyResolved(ApprovalState::Approved)));
    }

    #[tokio::test]
    async fn test_fsm_rejects_digest_mismatch() {
        let manager = ApprovalManager::new("inst_A".to_string(), 90_000);
        let (_rx, expires_at) = manager
            .create_pending_request(
                "req_003".to_string(),
                "sess_001".to_string(),
                "Bash".to_string(),
                "digest_correct".to_string(),
                None,
            )
            .await;

        let err = manager.resolve_decision(
            "req_003",
            "sess_001",
            "digest_TAMPERED",
            "allow",
            None,
            "dev_mobile_001",
            expires_at - 1000,
        ).await.unwrap_err();

        assert_eq!(err, FsmError::DigestMismatch {
            expected: "digest_correct".to_string(),
            received: "digest_TAMPERED".to_string(),
        });
        // Still pending
        assert_eq!(manager.get_state("req_003").await, Some(ApprovalState::Pending));
    }

    #[tokio::test]
    async fn test_fsm_rejects_expired_decision() {
        let manager = ApprovalManager::new("inst_A".to_string(), 10); // 10ms timeout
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

        let err = manager.resolve_decision(
            "req_004",
            "sess_001",
            "digest_abc",
            "allow",
            None,
            "dev_mobile_001",
            expires_at + 100, // Late timestamp
        ).await.unwrap_err();

        match err {
            FsmError::Expired(_, _) => (),
            other => panic!("Expected Expired error, got {:?}", other),
        }

        // Receiver got fail-closed denial
        let rx_res = rx.await.unwrap();
        assert!(!rx_res.allow);
    }
}
