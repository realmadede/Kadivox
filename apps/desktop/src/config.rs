use std::io::Write;
use std::net::SocketAddr;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct DesktopConfig {
    pub installation_id: String,
    pub listen_addr: SocketAddr,
    pub cloud_url: String,
    pub auth_token: String,
    pub approval_timeout_ms: u64,
    pub hook_secret: String,
    pub hook_secret_file: Option<PathBuf>,
}

fn persist_runtime_hook_secret(secret: &str) -> Option<PathBuf> {
    let base_dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let path = base_dir.join("kadivox-hook.secret");

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)
        {
            if file.write_all(secret.as_bytes()).is_ok() {
                return Some(path);
            }
        }
    }

    #[cfg(not(unix))]
    {
        if std::fs::write(&path, secret.as_bytes()).is_ok() {
            return Some(path);
        }
    }

    None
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

        let (hook_secret, hook_secret_file) = match std::env::var("KADIVOX_HOOK_SECRET") {
            Ok(val) if !val.trim().is_empty() => (val.trim().to_string(), None),
            _ => {
                let generated = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
                let secret_path = persist_runtime_hook_secret(&generated);
                (generated, secret_path)
            }
        };

        Self {
            installation_id,
            listen_addr,
            cloud_url,
            auth_token,
            approval_timeout_ms,
            hook_secret,
            hook_secret_file,
        }
    }
}
