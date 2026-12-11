import WebSocket from "ws";
import { PROTOCOL_VERSION } from "@kadivox/protocol";

const RELAY_BASE_URL = "http://127.0.0.1:8787";
const RELAY_WS_URL = "ws://127.0.0.1:8787/ws";

interface TestResult {
  step: string;
  status: "PASS" | "FAIL";
  details?: string;
}

const results: TestResult[] = [];

function record(step: string, passed: boolean, details?: string) {
  results.push({ step, status: passed ? "PASS" : "FAIL", details });
  console.log(`[${passed ? "PASS" : "FAIL"}] ${step}${details ? ` - ${details}` : ""}`);
}

async function run() {
  console.log("=== Starting Live Cloud Relay Verification Probe ===");

  // 1. Health check HTTP GET
  try {
    const res = await fetch(`${RELAY_BASE_URL}/health`);
    const data = await res.json() as any;
    const ok = res.status === 200 && data.status === "ok" && data.protocol_version === PROTOCOL_VERSION;
    record("1. GET /health verification", ok, `status=${res.status}, version=${data.protocol_version}`);
  } catch (err: any) {
    record("1. GET /health verification", false, err.message);
  }

  // 2. Unauthorized connection rejection
  try {
    const wsUnauth = new WebSocket(RELAY_WS_URL, {
      headers: { Authorization: "Bearer token_invalid_xyz" },
    });
    const rejected = await new Promise<boolean>((resolve) => {
      wsUnauth.on("unexpected-response", (_req, res) => {
        resolve(res.statusCode === 401);
      });
      wsUnauth.on("open", () => resolve(false));
      wsUnauth.on("error", () => resolve(true));
      setTimeout(() => resolve(false), 3000);
    });
    record("2. Rejection of invalid credentials (HTTP 401)", rejected);
    wsUnauth.terminate();
  } catch (err: any) {
    record("2. Rejection of invalid credentials (HTTP 401)", false, err.message);
  }

  // 3. Connect Desktop Client (inst_A) and Mobile Client (dev_mobile_A1)
  let wsDesktop: WebSocket | null = null;
  let wsMobile: WebSocket | null = null;

  try {
    wsDesktop = new WebSocket(RELAY_WS_URL, {
      headers: { Authorization: "Bearer token_desktop_instA" },
    });
    wsMobile = new WebSocket(RELAY_WS_URL, {
      headers: { Authorization: "Bearer token_mobile_A1" },
    });

    const connectionsEstablished = await new Promise<boolean>((resolve) => {
      let dOpen = false;
      let mOpen = false;
      wsDesktop!.on("open", () => {
        dOpen = true;
        if (mOpen) resolve(true);
      });
      wsMobile!.on("open", () => {
        mOpen = true;
        if (dOpen) resolve(true);
      });
      setTimeout(() => resolve(dOpen && mOpen), 5000);
    });

    record("3. Authorized WebSocket connection establishment", connectionsEstablished);

    if (connectionsEstablished) {
      // 4. Desktop sends approval.request -> Mobile receives it
      const reqId = "req_live_probe_001";
      const approvalMsg = {
        v: PROTOCOL_VERSION,
        id: "msg_req_001",
        type: "approval.request",
        ts: Date.now(),
        from: "inst_A",
        to: "mobile",
        payload: {
          request_id: reqId,
          session_id: "sess_live_001",
          tool_name: "Bash",
          summary: "npm run test:unit",
          tool_input_preview: { command: "npm run test:unit", description: "Run test suite" },
          is_truncated: false,
          action_digest: "3813432bcc2df9f72f7dd1b700e2141ec959a567f6e3555401baf47d71cbc0e2",
          cwd: "/home/developer/project",
          expires_at: Date.now() + 90000,
        },
      };

      const mobileReceivedPromise = new Promise<any>((resolve) => {
        wsMobile!.on("message", (data) => {
          try {
            const parsed = JSON.parse(data.toString());
            resolve(parsed);
          } catch (e) {
            resolve(null);
          }
        });
        setTimeout(() => resolve(null), 4000);
      });

      wsDesktop!.send(JSON.stringify(approvalMsg));
      const receivedByMobile = await mobileReceivedPromise;
      const step4Pass = receivedByMobile && receivedByMobile.payload?.request_id === reqId;
      record("4. Desktop -> Mobile approval.request routing", Boolean(step4Pass), `received=${Boolean(receivedByMobile)}`);

      // 5. Mobile sends approval.decision -> Desktop receives it
      const decisionMsg = {
        v: PROTOCOL_VERSION,
        id: "msg_dec_001",
        type: "approval.decision",
        ts: Date.now(),
        from: "dev_mobile_A1",
        to: "inst_A",
        payload: {
          request_id: reqId,
          session_id: "sess_live_001",
          action_digest: "3813432bcc2df9f72f7dd1b700e2141ec959a567f6e3555401baf47d71cbc0e2",
          decision: "allow",
          decision_ts: Date.now(),
        },
        sig: "dummy_valid_test_signature_for_dev_mode",
      };

      const desktopReceivedPromise = new Promise<any>((resolve) => {
        wsDesktop!.on("message", (data) => {
          try {
            const parsed = JSON.parse(data.toString());
            resolve(parsed);
          } catch (e) {
            resolve(null);
          }
        });
        setTimeout(() => resolve(null), 4000);
      });

      wsMobile!.send(JSON.stringify(decisionMsg));
      const receivedByDesktop = await desktopReceivedPromise;
      const step5Pass = receivedByDesktop && receivedByDesktop.payload?.decision === "allow";
      record("5. Mobile -> Desktop approval.decision routing", Boolean(step5Pass), `decision=${receivedByDesktop?.payload?.decision}`);

      // 6. Cross-installation tenant isolation test
      // Mobile A1 attempts to send message to inst_B
      const crossTenantMsg = {
        v: PROTOCOL_VERSION,
        id: "msg_cross_001",
        type: "approval.decision",
        ts: Date.now(),
        from: "dev_mobile_A1",
        to: "inst_B", // Belongs to different tenant!
        payload: {
          request_id: "req_cross_001",
          session_id: "sess_cross_001",
          action_digest: "3813432bcc2df9f72f7dd1b700e2141ec959a567f6e3555401baf47d71cbc0e2",
          decision: "allow",
          decision_ts: Date.now(),
        },
        sig: "dummy_sig",
      };

      const mobileErrorPromise = new Promise<any>((resolve) => {
        wsMobile!.on("message", (data) => {
          try {
            const parsed = JSON.parse(data.toString());
            if (parsed.type === "error.response") {
              resolve(parsed);
            }
          } catch (e) {}
        });
        setTimeout(() => resolve(null), 3000);
      });

      wsMobile!.send(JSON.stringify(crossTenantMsg));
      const crossError = await mobileErrorPromise;
      const step6Pass = crossError && crossError.payload?.code === "CROSS_INSTALLATION_FORBIDDEN";
      record("6. Cross-installation isolation rejection (CROSS_INSTALLATION_FORBIDDEN)", Boolean(step6Pass), `code=${crossError?.payload?.code}`);
    }
  } finally {
    if (wsDesktop) wsDesktop.terminate();
    if (wsMobile) wsMobile.terminate();
  }

  console.log("=== Verification Summary ===");
  const allPassed = results.every((r) => r.status === "PASS");
  console.log(`Total Steps: ${results.length}, Passed: ${results.filter((r) => r.status === "PASS").length}, Failed: ${results.filter((r) => r.status === "FAIL").length}`);
  if (!allPassed) {
    process.exit(1);
  }
}

run().catch((e) => {
  console.error("Live probe runner error:", e);
  process.exit(1);
});
