#!/usr/bin/env python3
"""
Kadivox Phase 04: End-to-End Real Claude Code Integration Verification Test

Architecture under test:
Real Claude Code CLI (v2.1.299)
        | PermissionRequest (HTTP hook)
        v
Rust Kadivox Desktop Core (127.0.0.1:4049)
        | approval.request (WebSocket)
        v
Local Cloudflare Relay (127.0.0.1:8787)
        | WebSocket
        v
Simulated Mobile Client (dev_mobile_A1)
        | approval.decision
        v
Local Cloudflare Relay
        | WebSocket
        v
Rust Kadivox Desktop Core
        | allow / deny response
        v
Real Claude Code CLI
"""

import http.server
import json
import os
import subprocess
import sys
import threading
import time
import urllib.request

try:
    import websocket
except ImportError:
    # If websocket-client is not installed in system Python, install or use raw socket
    pass

CLAUDE_BIN = "/home/madede/.gemini/antigravity-cli/brain/3bfcc449-0ed9-494d-99c3-fe7a0569d596/scratch/claude-install/node_modules/.bin/claude"
SETTINGS_PATH = "/home/madede/BAGOMWA/PROJECTS/Kavodix/tests/disposable_claude_settings.json"
DESKTOP_BIN = "/home/madede/BAGOMWA/PROJECTS/Kavodix/apps/desktop/target/debug/kadivox-desktop"
WORK_DIR = "/home/madede/BAGOMWA/PROJECTS/Kavodix/tests/disposable_worktree"

os.makedirs(WORK_DIR, exist_ok=True)

test_results = []

def log(msg):
    print(f"[{time.strftime('%H:%M:%S')}] {msg}", flush=True)

def record(test_name, passed, details=""):
    status = "PASS" if passed else "FAIL"
    test_results.append({"test": test_name, "status": status, "details": details})
    log(f"[{status}] {test_name}: {details}")

# =========================================================================
# Mock Anthropic SSE Streaming Server
# =========================================================================
class MockAnthropicServer:
    def __init__(self, port=8080):
        self.port = port
        self.tool_to_request = None
        self.server = None
        self.thread = None

    def start(self, tool_to_request=None):
        self.tool_to_request = tool_to_request
        parent = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_HEAD(self):
                self.send_response(200)
                self.end_headers()

            def do_POST(self):
                length = int(self.headers.get('Content-Length', 0))
                body = json.loads(self.rfile.read(length))

                has_tool_result = any(
                    isinstance(m.get('content'), list) and any(c.get('type') == 'tool_result' for c in m['content'])
                    for m in body.get('messages', [])
                )

                self.send_response(200)
                self.send_header('Content-Type', 'text/event-stream')
                self.send_header('Cache-Control', 'no-cache')
                self.send_header('Connection', 'close')
                self.end_headers()

                if not has_tool_result and parent.tool_to_request:
                    tool_name, tool_input = parent.tool_to_request
                    events = [
                        ('message_start', {'type': 'message_start', 'message': {'id': 'msg_01', 'type': 'message', 'role': 'assistant', 'model': 'claude-3-7-sonnet-20250219', 'content': [], 'stop_reason': None, 'stop_sequence': None, 'usage': {'input_tokens': 10, 'output_tokens': 1}}}),
                        ('content_block_start', {'type': 'content_block_start', 'index': 0, 'content_block': {'type': 'tool_use', 'id': 'toolu_01', 'name': tool_name, 'input': {}}}),
                        ('content_block_delta', {'type': 'content_block_delta', 'index': 0, 'delta': {'type': 'input_json_delta', 'partial_json': json.dumps(tool_input)}}),
                        ('content_block_stop', {'type': 'content_block_stop', 'index': 0}),
                        ('message_delta', {'type': 'message_delta', 'delta': {'stop_reason': 'tool_use', 'stop_sequence': None}, 'usage': {'output_tokens': 10}}),
                        ('message_stop', {'type': 'message_stop'})
                    ]
                else:
                    events = [
                        ('message_start', {'type': 'message_start', 'message': {'id': 'msg_02', 'type': 'message', 'role': 'assistant', 'model': 'claude-3-7-sonnet-20250219', 'content': [], 'stop_reason': None, 'stop_sequence': None, 'usage': {'input_tokens': 10, 'output_tokens': 1}}}),
                        ('content_block_start', {'type': 'content_block_start', 'index': 0, 'content_block': {'type': 'text', 'text': 'Completed turn.'}}),
                        ('content_block_stop', {'type': 'content_block_stop', 'index': 0}),
                        ('message_delta', {'type': 'message_delta', 'delta': {'stop_reason': 'end_turn', 'stop_sequence': None}, 'usage': {'output_tokens': 10}}),
                        ('message_stop', {'type': 'message_stop'})
                    ]
                for ev, data in events:
                    line = f'event: {ev}\ndata: {json.dumps(data)}\n\n'
                    self.wfile.write(line.encode('utf-8'))
                self.wfile.flush()

            def log_message(self, *args): pass

        self.server = http.server.HTTPServer(('127.0.0.1', self.port), Handler)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()

    def stop(self):
        if self.server:
            self.server.shutdown()
            self.server.server_close()


def run_claude(prompt="test", timeout=12):
    cmd = [
        CLAUDE_BIN,
        '--settings', SETTINGS_PATH,
        '-p', prompt
    ]
    env = {
        'PATH': '/usr/bin:/bin',
        'ANTHROPIC_BASE_URL': 'http://127.0.0.1:8080',
        'ANTHROPIC_API_KEY': 'sk-ant-test-key-0001',
        'USER': 'madede',
        'HOME': '/home/madede'
    }
    return subprocess.run(cmd, capture_output=True, text=True, env=env, cwd=WORK_DIR, timeout=timeout)


# =========================================================================
# Main Test Suite
# =========================================================================
def main():
    log("=== Kadivox Phase 04 End-to-End Real Integration Test Suite ===")

    # 1. Check Cloud Relay
    try:
        req = urllib.request.urlopen("http://127.0.0.1:8787/health", timeout=3)
        relay_data = json.loads(req.read().decode())
        assert relay_data.get("status") == "ok"
        record("0. Cloud Relay Health Check", True, f"Service: {relay_data.get('service')}")
    except Exception as e:
        record("0. Cloud Relay Health Check", False, f"Cloud relay not running on 8787: {e}")
        sys.exit(1)

    # 2. Start Rust Desktop Daemon
    desktop_env = os.environ.copy()
    desktop_env["KADIVOX_INSTALLATION_ID"] = "inst_A"
    desktop_env["KADIVOX_LISTEN_ADDR"] = "127.0.0.1:4049"
    desktop_env["KADIVOX_CLOUD_URL"] = "ws://127.0.0.1:8787/ws"
    desktop_env["KADIVOX_AUTH_TOKEN"] = "token_desktop_instA"
    desktop_env["KADIVOX_APPROVAL_TIMEOUT_MS"] = "10000"

    log("Starting Rust Kadivox Desktop Core daemon...")
    desktop_proc = subprocess.Popen(
        [DESKTOP_BIN],
        env=desktop_env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True
    )
    time.sleep(1.0) # Allow HTTP & Cloud WS connection to initialize

    # Verify Desktop HTTP receiver is healthy
    try:
        req = urllib.request.urlopen("http://127.0.0.1:4049/health", timeout=3)
        desktop_data = json.loads(req.read().decode())
        assert desktop_data.get("status") == "ok"
        record("1. Rust Desktop Core Health Check", True, f"Listening on {desktop_data.get('bound_interface')}")
    except Exception as e:
        record("1. Rust Desktop Core Health Check", False, f"Failed to reach desktop daemon: {e}")
        desktop_proc.terminate()
        sys.exit(1)

    # Start Mock Anthropic SSE server
    api_server = MockAnthropicServer(8080)

    try:
        # TEST E2E-01: Approved Harmless Action Executes
        log("\n--- TEST E2E-01: Approved Harmless Action Executes ---")
        approved_target = "/tmp/kavodix_e2e_approved.txt"
        if os.path.exists(approved_target):
            os.remove(approved_target)

        # We will use Node.js script for mobile simulation client connecting to ws://127.0.0.1:8787/ws
        mobile_sim_script = """
const WebSocket = require('ws');
const ws = new WebSocket('ws://127.0.0.1:8787/ws', {
  headers: { Authorization: 'Bearer token_mobile_A1' }
});

ws.on('open', () => {
  console.log('[MOBILE] Connected to Cloud Relay');
});

ws.on('message', (data) => {
  const msg = JSON.parse(data.toString());
  if (msg.type === 'approval.request') {
    console.log('[MOBILE] Intercepted approval.request:', msg.payload.request_id, msg.payload.tool_name);
    // Send approval decision: allow
    const decision = {
      v: '1',
      id: 'msg_dec_' + Date.now(),
      type: 'approval.decision',
      ts: Date.now(),
      from: 'dev_mobile_A1',
      to: 'inst_A',
      payload: {
        request_id: msg.payload.request_id,
        session_id: msg.payload.session_id,
        action_digest: msg.payload.action_digest,
        decision: 'allow',
        decision_ts: Date.now()
      },
      sig: 'test_dev_sig'
    };
    ws.send(JSON.stringify(decision));
    console.log('[MOBILE] Sent ALLOW decision');
  }
});
"""
        sim_proc = subprocess.Popen(
            ["node", "-e", mobile_sim_script],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True
        )
        time.sleep(0.5)

        api_server.start(tool_to_request=("Bash", {"command": f"touch {approved_target}"}))
        claude_run = run_claude("e2e allow test", timeout=12)
        try:
            sim_proc.terminate()
            sim_out, sim_err = sim_proc.communicate(timeout=2)
        except Exception:
            sim_out, sim_err = "", ""
        log(f"Mobile simulation stdout: {sim_out}")
        log(f"Mobile simulation stderr: {sim_err}")
        log(f"Claude stdout: {claude_run.stdout}")
        log(f"Claude stderr: {claude_run.stderr}")
        api_server.stop()

        target_created = os.path.exists(approved_target)
        record(
            "TEST E2E-01: Approved Action Execution",
            target_created,
            f"Target file created: {target_created}, Claude exit: {claude_run.returncode}"
        )
        if target_created:
            os.remove(approved_target)

        # TEST E2E-02: Denied Action is Blocked
        log("\n--- TEST E2E-02: Denied Action is Blocked ---")
        denied_target = "/tmp/kavodix_e2e_denied.txt"
        if os.path.exists(denied_target):
            os.remove(denied_target)

        mobile_deny_script = """
const WebSocket = require('ws');
const ws = new WebSocket('ws://127.0.0.1:8787/ws', {
  headers: { Authorization: 'Bearer token_mobile_A1' }
});

ws.on('open', () => {});
ws.on('message', (data) => {
  const msg = JSON.parse(data.toString());
  if (msg.type === 'approval.request') {
    const decision = {
      v: '1',
      id: 'msg_dec_' + Date.now(),
      type: 'approval.decision',
      ts: Date.now(),
      from: 'dev_mobile_A1',
      to: 'inst_A',
      payload: {
        request_id: msg.payload.request_id,
        session_id: msg.payload.session_id,
        action_digest: msg.payload.action_digest,
        decision: 'deny',
        message: 'Security policy: blocked by user on phone.',
        decision_ts: Date.now()
      },
      sig: 'test_dev_sig'
    };
    ws.send(JSON.stringify(decision));
  }
});
"""
        sim_proc2 = subprocess.Popen(
            ["node", "-e", mobile_deny_script],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True
        )
        time.sleep(0.5)

        api_server.start(tool_to_request=("Bash", {"command": f"touch {denied_target}"}))
        claude_run2 = run_claude("e2e deny test", timeout=12)
        sim_proc2.terminate()
        api_server.stop()

        target_not_created = not os.path.exists(denied_target)
        record(
            "TEST E2E-02: Denied Action Blocked",
            target_not_created,
            f"Target file NOT created: {target_not_created}, Denial enforced."
        )

        # TEST E2E-03: Mismatched Action Digest Rejection
        log("\n--- TEST E2E-03: Mismatched Action Digest Rejection ---")
        tampered_target = "/tmp/kavodix_e2e_tampered.txt"
        if os.path.exists(tampered_target):
            os.remove(tampered_target)

        mobile_tamper_script = """
const WebSocket = require('ws');
const ws = new WebSocket('ws://127.0.0.1:8787/ws', {
  headers: { Authorization: 'Bearer token_mobile_A1' }
});

ws.on('open', () => {});
ws.on('message', (data) => {
  const msg = JSON.parse(data.toString());
  if (msg.type === 'approval.request') {
    const decision = {
      v: '1',
      id: 'msg_dec_' + Date.now(),
      type: 'approval.decision',
      ts: Date.now(),
      from: 'dev_mobile_A1',
      to: 'inst_A',
      payload: {
        request_id: msg.payload.request_id,
        session_id: msg.payload.session_id,
        action_digest: '0000000000000000000000000000000000000000000000000000000000000000', // TAMPERED DIGEST!
        decision: 'allow',
        decision_ts: Date.now()
      },
      sig: 'test_dev_sig'
    };
    ws.send(JSON.stringify(decision));
  }
});
"""
        sim_proc3 = subprocess.Popen(
            ["node", "-e", mobile_tamper_script],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True
        )
        time.sleep(0.5)

        api_server.start(tool_to_request=("Bash", {"command": f"touch {tampered_target}"}))
        # Hook timeout is 15s, so Claude Code will wait and time out / block because digest was rejected
        claude_run3 = run_claude("e2e digest tamper test", timeout=14)
        sim_proc3.terminate()
        api_server.stop()

        tampered_blocked = not os.path.exists(tampered_target)
        record(
            "TEST E2E-03: Mismatched Digest Rejected",
            tampered_blocked,
            f"Tampered action blocked: {tampered_blocked}"
        )

        # TEST E2E-04: Expiry Rejection & Fail-Closed
        log("\n--- TEST E2E-04: Late / Expired Decision Rejection ---")
        expired_target = "/tmp/kavodix_e2e_expired.txt"
        if os.path.exists(expired_target):
            os.remove(expired_target)

        # Mobile sleeps past hook timeout then sends allow
        mobile_late_script = """
const WebSocket = require('ws');
const ws = new WebSocket('ws://127.0.0.1:8787/ws', {
  headers: { Authorization: 'Bearer token_mobile_A1' }
});

ws.on('open', () => {});
ws.on('message', (data) => {
  const msg = JSON.parse(data.toString());
  if (msg.type === 'approval.request') {
    setTimeout(() => {
      const decision = {
        v: '1',
        id: 'msg_dec_' + Date.now(),
        type: 'approval.decision',
        ts: Date.now(),
        from: 'dev_mobile_A1',
        to: 'inst_A',
        payload: {
          request_id: msg.payload.request_id,
          session_id: msg.payload.session_id,
          action_digest: msg.payload.action_digest,
          decision: 'allow',
          decision_ts: Date.now()
        },
        sig: 'test_dev_sig'
      };
      ws.send(JSON.stringify(decision));
    }, 12000); // 12 seconds late (desktop timeout is 10s)
  }
});
"""
        sim_proc4 = subprocess.Popen(
            ["node", "-e", mobile_late_script],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True
        )
        time.sleep(0.5)

        api_server.start(tool_to_request=("Bash", {"command": f"touch {expired_target}"}))
        claude_run4 = run_claude("e2e expiry test", timeout=14)
        sim_proc4.terminate()
        api_server.stop()

        expired_blocked = not os.path.exists(expired_target)
        record(
            "TEST E2E-04: Expired Request Blocked",
            expired_blocked,
            f"Expired action blocked: {expired_blocked}"
        )

        # TEST E2E-05: Desktop Service Termination Fail-Closed
        log("\n--- TEST E2E-05: Service Shutdown Fail-Closed ---")
        shutdown_target = "/tmp/kavodix_e2e_shutdown.txt"
        if os.path.exists(shutdown_target):
            os.remove(shutdown_target)

        # Spawn a request, and terminate the desktop daemon mid-flight
        api_server.start(tool_to_request=("Bash", {"command": f"touch {shutdown_target}"}))
        
        # Kill desktop proc after 1 second of request arrival
        def kill_desktop():
            time.sleep(1.0)
            log("Sending SIGTERM to desktop daemon mid-flight...")
            desktop_proc.terminate()

        threading.Thread(target=kill_desktop, daemon=True).start()
        claude_run5 = run_claude("e2e shutdown test", timeout=6)
        api_server.stop()

        shutdown_blocked = not os.path.exists(shutdown_target)
        record(
            "TEST E2E-05: Service Shutdown Fail-Closed",
            shutdown_blocked,
            f"Action blocked on daemon termination: {shutdown_blocked}"
        )

    finally:
        api_server.stop()
        if desktop_proc.poll() is None:
            desktop_proc.terminate()

    log("\n=== Final Test Results Summary ===")
    total = len(test_results)
    passed = sum(1 for t in test_results if t["status"] == "PASS")
    failed = total - passed
    for t in test_results:
        log(f"[{t['status']}] {t['test']}: {t['details']}")

    log(f"\nTotal: {total}, Passed: {passed}, Failed: {failed}")
    if failed > 0:
        sys.exit(1)

if __name__ == "__main__":
    main()
