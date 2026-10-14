use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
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
    pub started_at: Instant,
    pub last_active_at: Instant,
    pub state: SessionLifecycle,
}

#[derive(Clone)]
pub struct SessionTracker {
    sessions: Arc<RwLock<HashMap<String, SessionEntry>>>,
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
        let mut lock = self.sessions.write().await;
        info!("Session started: session_id={}, cwd={}", session_id, cwd);
        lock.insert(
            session_id.clone(),
            SessionEntry {
                session_id,
                cwd,
                started_at: now,
                last_active_at: now,
                state: SessionLifecycle::Active,
            },
        );
    }

    /// Records activity timestamp
    pub async fn touch_session(&self, session_id: &str) {
        let mut lock = self.sessions.write().await;
        if let Some(entry) = lock.get_mut(session_id) {
            entry.last_active_at = Instant::now();
        }
    }

    /// Records session end upon `SessionEnd`
    pub async fn on_session_end(&self, session_id: &str) {
        let mut lock = self.sessions.write().await;
        if let Some(entry) = lock.get_mut(session_id) {
            entry.state = SessionLifecycle::Ended;
            entry.last_active_at = Instant::now();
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

    /// Returns the working directory of a session if known
    pub async fn get_session_cwd(&self, session_id: &str) -> Option<String> {
        let lock = self.sessions.read().await;
        lock.get(session_id).map(|e| e.cwd.clone())
    }

    /// Returns count of active sessions
    pub async fn active_session_count(&self) -> usize {
        let lock = self.sessions.read().await;
        lock.values().filter(|e| e.state == SessionLifecycle::Active).count()
    }
}
