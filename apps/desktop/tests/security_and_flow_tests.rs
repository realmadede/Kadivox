use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use uuid::Uuid;

use kadivox_desktop::adapter::claude_code::{
    ClaudeCodeAdapter, ClaudePermissionRequest, ClaudePermissionResponse,
};
use kadivox_desktop::fsm::approval::ApprovalManager;
use kadivox_desktop::server::http::HttpServer;
use kadivox_desktop::session::tracker::SessionTracker;

#[tokio::test]
async fn test_sec_loopback_binding_enforcement() {
    let approval_mgr = ApprovalManager::new("inst_A".to_string(), 90_000);
    let session_trk = SessionTracker::new();
    let (tx, _rx) = mpsc::channel(10);
    let adapter = ClaudeCodeAdapter::new("inst_A".to_string(), approval_mgr, session_trk, tx);

    // Attempting to bind to 0.0.0.0 (public non-loopback) must panic per security invariant
    let public_addr: SocketAddr = "0.0.0.0:4049".parse().unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        HttpServer::new(public_addr, adapter);
    }));
    assert!(result.is_err(), "Must panic when binding to non-loopback interface");
}

#[tokio::test]
async fn test_sec_http_endpoints_and_size_limits() {
    let approval_mgr = ApprovalManager::new("inst_A".to_string(), 90_000);
    let session_trk = SessionTracker::new();
    let (tx, _rx) = mpsc::channel(10);
    let adapter = ClaudeCodeAdapter::new("inst_A".to_string(), approval_mgr, session_trk, tx);

    let listen_addr: SocketAddr = "127.0.0.1:4059".parse().unwrap();
    let server = HttpServer::new(listen_addr, adapter);

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let server_handle = tokio::spawn(async move {
        let _ = server.run(async { let _ = shutdown_rx.await; }).await;
    });

    // Wait for server to bind
    tokio::time::sleep(Duration::from_millis(50)).await;

    // 1. Test GET /health over raw loopback TCP stream
    let mut stream = TcpStream::connect("127.0.0.1:4059").await.unwrap();
    let get_req = "GET /health HTTP/1.1\r\nHost: 127.0.0.1:4059\r\nConnection: close\r\n\r\n";
    stream.write_all(get_req.as_bytes()).await.unwrap();
    let mut resp = String::new();
    stream.read_to_string(&mut resp).await.unwrap();
    assert!(resp.starts_with("HTTP/1.1 200 OK"), "Expected 200 OK, got: {}", resp);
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
    // Send 70 KiB bytes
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
async fn test_full_roundtrip_allow_and_deny_flow() {
    let approval_mgr = ApprovalManager::new("inst_A".to_string(), 90_000);
    let session_trk = SessionTracker::new();
    let (tx, mut rx) = mpsc::channel(10);
    let adapter = ClaudeCodeAdapter::new(
        "inst_A".to_string(),
        approval_mgr.clone(),
        session_trk.clone(),
        tx,
    );

    let session_id = format!("sess_{}", Uuid::now_v7());
    let cwd = "/home/developer/test_project".to_string();

    // 1. SessionStart
    let start_res = adapter
        .handle_session_start(kadivox_desktop::adapter::claude_code::ClaudeSessionStartRequest {
            hook_event_name: Some("SessionStart".to_string()),
            session_id: session_id.clone(),
            cwd: cwd.clone(),
            transcript_path: None,
            source: Some("startup".to_string()),
        })
        .await;
    assert_eq!(start_res.status, "ok");
    assert!(session_trk.is_session_active(&session_id).await);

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

    // Simulated cloud relay intercepts outbound approval.request
    let outbound_envelope = rx.recv().await.unwrap();
    assert_eq!(outbound_envelope.msg_type, "approval.request");
    assert_eq!(outbound_envelope.payload.tool_name, "Bash");
    let req_id = outbound_envelope.payload.request_id.clone();
    let digest = outbound_envelope.payload.action_digest.clone();

    // Simulated mobile client sends back allow decision
    let res = approval_mgr
        .resolve_decision(
            &req_id,
            &session_id,
            &digest,
            "allow",
            None,
            "dev_mobile_001",
            outbound_envelope.payload.expires_at as u64 - 1000,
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

    let outbound_envelope2 = rx.recv().await.unwrap();
    let req_id2 = outbound_envelope2.payload.request_id.clone();
    let digest2 = outbound_envelope2.payload.action_digest.clone();

    let res_deny = approval_mgr
        .resolve_decision(
            &req_id2,
            &session_id,
            &digest2,
            "deny",
            Some("Dangerous command blocked by user on mobile.".to_string()),
            "dev_mobile_001",
            outbound_envelope2.payload.expires_at as u64 - 1000,
        )
        .await;
    assert!(res_deny.is_ok());

    let hook_res2: ClaudePermissionResponse = deny_task.await.unwrap();
    assert_eq!(hook_res2.hook_specific_output.decision.behavior, "deny");
    assert_eq!(
        hook_res2.hook_specific_output.decision.message.unwrap(),
        "Dangerous command blocked by user on mobile."
    );
}

#[tokio::test]
async fn test_sec_fail_closed_on_shutdown() {
    let approval_mgr = ApprovalManager::new("inst_A".to_string(), 90_000);
    let session_trk = SessionTracker::new();
    let (tx, _rx) = mpsc::channel(10);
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

    // Simulate abrupt daemon shutdown
    approval_mgr.shutdown().await;

    let res = req_task.await.unwrap();
    // Invariant: Must fail closed with deny
    assert_eq!(res.hook_specific_output.decision.behavior, "deny");
    assert!(res.hook_specific_output.decision.message.unwrap().contains("shutting down"));
}
