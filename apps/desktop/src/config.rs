use std::net::SocketAddr;

#[derive(Debug, Clone)]
pub struct DesktopConfig {
    pub installation_id: String,
    pub listen_addr: SocketAddr,
    pub cloud_url: String,
    pub auth_token: String,
    pub approval_timeout_ms: u64,
}

impl DesktopConfig {
    pub fn from_env() -> Self {
        let installation_id = std::env::var("KADIVOX_INSTALLATION_ID")
            .unwrap_or_else(|_| "inst_A".to_string());

        let listen_addr: SocketAddr = std::env::var("KADIVOX_LISTEN_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:4049".to_string())
            .parse()
            .expect("Invalid KADIVOX_LISTEN_ADDR");

        let cloud_url = std::env::var("KADIVOX_CLOUD_URL")
            .unwrap_or_else(|_| "ws://127.0.0.1:8787/ws".to_string());

        let auth_token = std::env::var("KADIVOX_AUTH_TOKEN")
            .unwrap_or_else(|_| "token_desktop_instA".to_string());

        let approval_timeout_ms: u64 = std::env::var("KADIVOX_APPROVAL_TIMEOUT_MS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(crate::protocol::messages::DEFAULT_APPROVAL_TIMEOUT_MS);

        Self {
            installation_id,
            listen_addr,
            cloud_url,
            auth_token,
            approval_timeout_ms,
        }
    }
}
