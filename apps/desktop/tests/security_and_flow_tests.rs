use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use uuid::Uuid;

use kadivox_desktop::adapter::claude_code::{
    ClaudeCodeAdapter, ClaudePermissionRequest, ClaudePermissionResponse, ClaudeSessionEndRequest,
    ClaudeSessionStartRequest,
};
use kadivox_desktop::fsm::approval::{ApprovalManager, FsmError};
use kadivox_desktop::protocol::messages::{ApprovalRequestPayload, GenericEnvelope};
use kadivox_desktop::server::http::HttpServer;
use kadivox_desktop::session::tracker::SessionTracker;

async fn recv_until_type(
    rx: &mut mpsc::Receiver<GenericEnvelope>,
    expected_type: &str,
) -> GenericEnvelope {
    while let Some(env) = rx.recv().await {
        if env.msg_type == expected_type {
            return env;
        }
    }
    panic!("Channel closed before receiving {}", expected_type);
}

#[tokio::test]
async fn test_sec_loopback_binding_enforcement() {
    let approval_mgr = ApprovalManager::new(90_000);
    let session_trk = SessionTracker::new();
    let (tx, _rx) = mpsc::channel(10);
    let adapter = ClaudeCodeAdapter::new("inst_A".to_string(), approval_mgr, session_trk, tx);

    // Attempting to bind to 0.0.0.0 (public non-loopback) must panic per security invariant
    let public_addr: SocketAddr = "0.0.0.0:4049".parse().unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        HttpServer::new(public_addr, adapter);
    }));
    assert!(
        result.is_err(),
        "Must panic when binding to non-loopback interface"
    );
}

#[tokio::test]
async fn test_sec_http_endpoints_and_size_limits() {
    let approval_mgr = ApprovalManager::new(90_000);
    let session_trk = SessionTracker::new();
    let (tx, _rx) = mpsc::channel(10);
    let adapter = ClaudeCodeAdapter::new("inst_A".to_string(), approval_mgr, session_trk, tx);

    let listen_addr: SocketAddr = "127.0.0.1:4059".parse().unwrap();
    let server = HttpServer::new(listen_addr, adapter);

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let server_handle = tokio::spawn(async move {
        let _ = server
            .run(async {
                let _ = shutdown_rx.await;
            })
            .await;
    });

    // Wait for server to bind
    tokio::time::sleep(Duration::from_millis(50)).await;

    // 1. Test GET /health over raw loopback TCP stream
    let mut stream = TcpStream::connect("127.0.0.1:4059").await.unwrap();
    let get_req = "GET /health HTTP/1.1\r\nHost: 127.0.0.1:4059\r\nConnection: close\r\n\r\n";
    stream.write_all(get_req.as_bytes()).await.unwrap();
    let mut resp = String::new();
    stream.read_to_string(&mut resp).await.unwrap();
    assert!(
        resp.starts_with("HTTP/1.1 200 OK"),
        "Expected 200 OK, got: {}",
        resp
    );
    assert!(resp.contains("\"status\":\"ok\""));
    assert!(resp.contains("\"bound_interface\":\"loopback\""));

    // 2. Test Malformed JSON rejected (400 / 422)
    let mut stream2 = TcpStream::connect("127.0.0.1:4059").await.unwrap();
    let bad_body = "not json at all";
    let bad_req = format!(
        "POST /hooks/claude/permission-request HTTP/1.1\r\nHost: 127.0.0.1:4059\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        bad_body.len(),
        bad_body
    );
    stream2.write_all(bad_req.as_bytes()).await.unwrap();
    let mut resp2 = String::new();
    stream2.read_to_string(&mut resp2).await.unwrap();
    assert!(
        resp2.starts_with("HTTP/1.1 400") || resp2.starts_with("HTTP/1.1 422"),
        "Expected 400 or 422, got: {}",
        resp2
    );

    // 3. Test Oversized payload (> 64 KiB) rejected with 413 Payload Too Large
    let mut stream3 = TcpStream::connect("127.0.0.1:4059").await.unwrap();
    let oversized_len = 70 * 1024; // 70 KiB
    let header = format!(
        "POST /hooks/claude/permission-request HTTP/1.1\r\nHost: 127.0.0.1:4059\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        oversized_len
    );
    stream3.write_all(header.as_bytes()).await.unwrap();
    let chunk = vec![b'x'; oversized_len];
    let _ = stream3.write_all(&chunk).await;
    let mut resp3 = String::new();
    let _ = stream3.read_to_string(&mut resp3).await;
    assert!(
        resp3.contains("413") || resp3.contains("Payload Too Large"),
        "Expected 413 Payload Too Large, got: {}",
        resp3
    );

    // Shutdown server
    let _ = shutdown_tx.send(());
    let _ = server_handle.await;
}

#[tokio::test]
async fn test_sec_t9_loopback_hook_secret_authentication() {
    let approval_mgr = ApprovalManager::new(90_000);
    let session_trk = SessionTracker::new();
    let (tx, _rx) = mpsc::channel(16);
    let adapter = ClaudeCodeAdapter::new("inst_A".to_string(), approval_mgr, session_trk, tx);

    let listen_addr: SocketAddr = "127.0.0.1:4061".parse().unwrap();
    let secret = "test_secret_019345a67890abcdef".to_string();
    let server = HttpServer::with_hook_secret(listen_addr, adapter, secret.clone());

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let server_handle = tokio::spawn(async move {
        let _ = server
            .run(async {
                let _ = shutdown_rx.await;
            })
            .await;
    });

    tokio::time::sleep(Duration::from_millis(50)).await;

    let body = r#"{"session_id":"sess_t9","cwd":"/tmp"}"#;

    // 1. Missing secret -> 401 Unauthorized
    let mut s1 = TcpStream::connect("127.0.0.1:4061").await.unwrap();
    let req_no_auth = format!(
        "POST /hooks/claude/session-start HTTP/1.1\r\nHost: 127.0.0.1:4061\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    s1.write_all(req_no_auth.as_bytes()).await.unwrap();
    let mut r1 = String::new();
    s1.read_to_string(&mut r1).await.unwrap();
    assert!(
        r1.starts_with("HTTP/1.1 401"),
        "Expected 401 without secret, got: {}",
        r1
    );

    // 2. Wrong secret -> 401 Unauthorized
    let mut s2 = TcpStream::connect("127.0.0.1:4061").await.unwrap();
    let req_wrong_auth = format!(
        "POST /hooks/claude/session-start HTTP/1.1\r\nHost: 127.0.0.1:4061\r\nContent-Type: application/json\r\nX-Kadivox-Hook-Secret: wrong_secret\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    s2.write_all(req_wrong_auth.as_bytes()).await.unwrap();
    let mut r2 = String::new();
    s2.read_to_string(&mut r2).await.unwrap();
    assert!(
        r2.starts_with("HTTP/1.1 401"),
        "Expected 401 with wrong secret, got: {}",
        r2
    );

    // 3. Correct secret -> 200 OK
    let mut s3 = TcpStream::connect("127.0.0.1:4061").await.unwrap();
    let req_valid_auth = format!(
        "POST /hooks/claude/session-start HTTP/1.1\r\nHost: 127.0.0.1:4061\r\nContent-Type: application/json\r\nX-Kadivox-Hook-Secret: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        secret,
        body.len(),
        body
    );
    s3.write_all(req_valid_auth.as_bytes()).await.unwrap();
    let mut r3 = String::new();
    s3.read_to_string(&mut r3).await.unwrap();
    assert!(
        r3.starts_with("HTTP/1.1 200 OK"),
        "Expected 200 OK with valid secret, got: {}",
        r3
    );

    let _ = shutdown_tx.send(());
    let _ = server_handle.await;
}

#[tokio::test]
async fn test_full_roundtrip_allow_deny_and_presence_session_sync() {
    let approval_mgr = ApprovalManager::new(90_000);
    let session_trk = SessionTracker::new();
    let (tx, mut rx) = mpsc::channel(32);
    let adapter = ClaudeCodeAdapter::new(
        "inst_A".to_string(),
        approval_mgr.clone(),
        session_trk.clone(),
        tx,
    );

    let session_id = format!("sess_{}", Uuid::now_v7());
    let cwd = "/home/developer/test_project".to_string();

    // 1. SessionStart -> must emit session.update (idle) and desktop.presence (online, 1 active session)
    let start_res = adapter
        .handle_session_start(ClaudeSessionStartRequest {
            hook_event_name: Some("SessionStart".to_string()),
            session_id: session_id.clone(),
            cwd: cwd.clone(),
            transcript_path: None,
            source: Some("startup".to_string()),
        })
        .await;
    assert_eq!(start_res.status, "ok");
    assert!(session_trk.is_session_active(&session_id).await);

    let sess_start_env = rx.recv().await.unwrap();
    assert_eq!(sess_start_env.msg_type, "session.update");
    assert_eq!(sess_start_env.payload["session_id"], session_id);
    assert_eq!(sess_start_env.payload["status"], "idle");

    let pres_env = rx.recv().await.unwrap();
    assert_eq!(pres_env.msg_type, "desktop.presence");
    assert_eq!(pres_env.payload["status"], "online");
    assert_eq!(pres_env.payload["active_agent_sessions"], 1);

    // 2. PermissionRequest -> Allow
    let adapter_clone = adapter.clone();
    let session_id_clone = session_id.clone();
    let cwd_clone = cwd.clone();

    let request_task = tokio::spawn(async move {
        let req = ClaudePermissionRequest {
            hook_event_name: Some("PermissionRequest".to_string()),
            session_id: session_id_clone,
            cwd: cwd_clone,
            transcript_path: None,
            tool_name: "Bash".to_string(),
            tool_input: serde_json::json!({ "command": "touch /tmp/test_approved.txt" }),
            permission_suggestions: None,
        };
        adapter_clone.handle_permission_request(req).await
    });

    let outbound_envelope = recv_until_type(&mut rx, "approval.request").await;
    let approval_payload: ApprovalRequestPayload =
        serde_json::from_value(outbound_envelope.payload).unwrap();
    assert_eq!(approval_payload.tool_name, "Bash");
    let req_id = approval_payload.request_id.clone();
    let digest = approval_payload.action_digest.clone();

    // Simulated mobile client sends back allow decision
    let res = approval_mgr
        .resolve_decision(
            &req_id,
            &session_id,
            &digest,
            "allow",
            None,
            "dev_mobile_001",
            approval_payload.expires_at as u64 - 1000,
        )
        .await;
    assert!(res.is_ok());

    let hook_res: ClaudePermissionResponse = request_task.await.unwrap();
    assert_eq!(hook_res.hook_specific_output.decision.behavior, "allow");

    // 3. PermissionRequest -> Deny
    let adapter_clone2 = adapter.clone();
    let session_id_clone2 = session_id.clone();
    let cwd_clone2 = cwd.clone();

    let deny_task = tokio::spawn(async move {
        let req = ClaudePermissionRequest {
            hook_event_name: Some("PermissionRequest".to_string()),
            session_id: session_id_clone2,
            cwd: cwd_clone2,
            transcript_path: None,
            tool_name: "Bash".to_string(),
            tool_input: serde_json::json!({ "command": "rm -rf /" }),
            permission_suggestions: None,
        };
        adapter_clone2.handle_permission_request(req).await
    });

    let outbound_envelope2 = recv_until_type(&mut rx, "approval.request").await;
    let approval_payload2: ApprovalRequestPayload =
        serde_json::from_value(outbound_envelope2.payload).unwrap();
    let req_id2 = approval_payload2.request_id.clone();
    let digest2 = approval_payload2.action_digest.clone();

    let res_deny = approval_mgr
        .resolve_decision(
            &req_id2,
            &session_id,
            &digest2,
            "deny",
            Some("Dangerous command blocked by user on mobile.".to_string()),
            "dev_mobile_001",
            approval_payload2.expires_at as u64 - 1000,
        )
        .await;
    assert!(res_deny.is_ok());

    let hook_res2: ClaudePermissionResponse = deny_task.await.unwrap();
    assert_eq!(hook_res2.hook_specific_output.decision.behavior, "deny");
    assert_eq!(
        hook_res2.hook_specific_output.decision.message.unwrap(),
        "Dangerous command blocked by user on mobile."
    );

    // 4. Truncated Bash request -> Desktop FSM blocks remote allow (SEC-07)
    let adapter_clone3 = adapter.clone();
    let session_id_clone3 = session_id.clone();
    let cwd_clone3 = cwd.clone();
    let huge_bash = (0..80)
        .map(|i| format!("echo line_{}_with_unicode_🚀", i))
        .collect::<Vec<_>>()
        .join("\n");

    let trunc_task = tokio::spawn(async move {
        let req = ClaudePermissionRequest {
            hook_event_name: Some("PermissionRequest".to_string()),
            session_id: session_id_clone3,
            cwd: cwd_clone3,
            transcript_path: None,
            tool_name: "Bash".to_string(),
            tool_input: serde_json::json!({ "command": huge_bash }),
            permission_suggestions: None,
        };
        adapter_clone3.handle_permission_request(req).await
    });

    let trunc_env = recv_until_type(&mut rx, "approval.request").await;
    let trunc_payload: ApprovalRequestPayload =
        serde_json::from_value(trunc_env.payload).unwrap();
    assert!(trunc_payload.is_truncated);

    let trunc_allow_err = approval_mgr
        .resolve_decision_with_ack(
            &trunc_payload.request_id,
            &session_id,
            &trunc_payload.action_digest,
            "allow",
            None,
            "dev_mobile_001",
            trunc_payload.expires_at as u64 - 1000,
            true,
        )
        .await
        .unwrap_err();
    assert_eq!(
        trunc_allow_err,
        FsmError::TruncatedActionBlocked {
            tool_name: "Bash".to_string()
        }
    );

    // SessionEnd interrupts the pending truncated request and emits terminated session.update
    let end_res = adapter
        .handle_session_end(ClaudeSessionEndRequest {
            hook_event_name: Some("SessionEnd".to_string()),
            session_id: session_id.clone(),
            cwd: cwd.clone(),
        })
        .await;
    assert_eq!(end_res.status, "ok");

    let trunc_hook_res = trunc_task.await.unwrap();
    assert_eq!(trunc_hook_res.hook_specific_output.decision.behavior, "deny");
}

#[tokio::test]
async fn test_sec_fail_closed_on_shutdown() {
    let approval_mgr = ApprovalManager::new(90_000);
    let session_trk = SessionTracker::new();
    let (tx, _rx) = mpsc::channel(16);
    let adapter = ClaudeCodeAdapter::new(
        "inst_A".to_string(),
        approval_mgr.clone(),
        session_trk.clone(),
        tx,
    );

    let session_id = "sess_shutdown_001".to_string();
    let adapter_clone = adapter.clone();

    let req_task = tokio::spawn(async move {
        let req = ClaudePermissionRequest {
            hook_event_name: Some("PermissionRequest".to_string()),
            session_id,
            cwd: "/tmp".to_string(),
            transcript_path: None,
            tool_name: "Bash".to_string(),
            tool_input: serde_json::json!({ "command": "echo test" }),
            permission_suggestions: None,
        };
        adapter_clone.handle_permission_request(req).await
    });

    tokio::time::sleep(Duration::from_millis(50)).await;

    // Simulate daemon shutdown
    let cancelled = approval_mgr.shutdown().await;
    assert_eq!(cancelled.len(), 1);

    let res = req_task.await.unwrap();
    // Invariant: Must fail closed with deny
    assert_eq!(res.hook_specific_output.decision.behavior, "deny");
    assert!(res
        .hook_specific_output
        .decision
        .message
        .unwrap()
        .contains("shutting down"));
}
