use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
use tracing::info;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionLifecycle {
    Active,
    Ended,
}

impl std::fmt::Display for SessionLifecycle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionLifecycle::Active => write!(f, "active"),
            SessionLifecycle::Ended => write!(f, "ended"),
        }
    }
}

/// Minimal session metadata tracked strictly for active lifecycle management.
/// In accordance with privacy & scope guidelines:
/// - No transcript content is captured or stored in memory.
/// - No unrelated process scanning or system surveillance is performed.
#[derive(Debug, Clone)]
pub struct SessionEntry {
    pub session_id: String,
    pub cwd: String,
    pub last_active_at: Instant,
    pub last_activity_epoch_ms: i64,
    pub active_tool: Option<String>,
    pub state: SessionLifecycle,
}

fn now_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[derive(Clone)]
pub struct SessionTracker {
    sessions: Arc<RwLock<HashMap<String, SessionEntry>>>,
}

impl Default for SessionTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionTracker {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Records or updates a session upon `SessionStart`
    pub async fn on_session_start(&self, session_id: String, cwd: String) {
        let now = Instant::now();
        let epoch_ms = now_epoch_ms();
        let mut lock = self.sessions.write().await;

        // Prune ended entries if map grows beyond 128 sessions
        if lock.len() >= 128 {
            lock.retain(|_, entry| entry.state == SessionLifecycle::Active);
        }

        info!("Session started: session_id={}, cwd={}", session_id, cwd);
        lock.insert(
            session_id.clone(),
            SessionEntry {
                session_id,
                cwd,
                last_active_at: now,
                last_activity_epoch_ms: epoch_ms,
                active_tool: None,
                state: SessionLifecycle::Active,
            },
        );
    }

    /// Ensures a session is tracked as active (e.g. if attached mid-session on PermissionRequest)
    pub async fn ensure_active_with_tool(
        &self,
        session_id: &str,
        cwd: &str,
        active_tool: Option<String>,
    ) {
        let now = Instant::now();
        let epoch_ms = now_epoch_ms();
        let mut lock = self.sessions.write().await;

        if let Some(entry) = lock.get_mut(session_id) {
            entry.last_active_at = now;
            entry.last_activity_epoch_ms = epoch_ms;
            entry.cwd = cwd.to_string();
            entry.active_tool = active_tool;
            entry.state = SessionLifecycle::Active;
        } else {
            lock.insert(
                session_id.to_string(),
                SessionEntry {
                    session_id: session_id.to_string(),
                    cwd: cwd.to_string(),
                    last_active_at: now,
                    last_activity_epoch_ms: epoch_ms,
                    active_tool,
                    state: SessionLifecycle::Active,
                },
            );
        }
    }

    /// Records activity timestamp and clears or updates active tool if session is still active
    pub async fn set_active_tool(&self, session_id: &str, active_tool: Option<String>) -> Option<SessionEntry> {
        let mut lock = self.sessions.write().await;
        if let Some(entry) = lock.get_mut(session_id) {
            if entry.state == SessionLifecycle::Active {
                entry.last_active_at = Instant::now();
                entry.last_activity_epoch_ms = now_epoch_ms();
                entry.active_tool = active_tool;
                return Some(entry.clone());
            }
        }
        None
    }

    /// Records session end upon `SessionEnd`
    pub async fn on_session_end(&self, session_id: &str) {
        let mut lock = self.sessions.write().await;
        if let Some(entry) = lock.get_mut(session_id) {
            entry.state = SessionLifecycle::Ended;
            entry.active_tool = None;
            entry.last_active_at = Instant::now();
            entry.last_activity_epoch_ms = now_epoch_ms();
            info!("Session ended: session_id={}", session_id);
        }
    }

    /// Returns whether a session is currently recorded and active
    pub async fn is_session_active(&self, session_id: &str) -> bool {
        let lock = self.sessions.read().await;
        lock.get(session_id)
            .map(|e| e.state == SessionLifecycle::Active)
            .unwrap_or(false)
    }

    /// Returns count of active sessions
    pub async fn active_session_count(&self) -> usize {
        let lock = self.sessions.read().await;
        lock.values().filter(|e| e.state == SessionLifecycle::Active).count()
    }

    /// Returns snapshot of all active sessions for reconnect synchronization
    pub async fn active_sessions(&self) -> Vec<SessionEntry> {
        let lock = self.sessions.read().await;
        lock.values()
            .filter(|e| e.state == SessionLifecycle::Active)
            .cloned()
            .collect()
    }
}
