import { describe, it, expect } from "vitest";
import {
  parseFrame,
  serializeFrame,
  computeActionDigest,
  canonicalizeJson,
  PROTOCOL_VERSION,
  MAX_FRAME_SIZE_BYTES,
  ProtocolError,
  ProtocolErrorCode,
  AnyProtocolEnvelope,
} from "../src/index.js";

describe("Kadivox Protocol v1 Contracts & Framing", () => {
  const baseTimestamp = 1776123456789;

  it("accepts valid handshake.hello envelope", () => {
    const raw = JSON.stringify({
      v: PROTOCOL_VERSION,
      id: "msg_hello_001",
      type: "handshake.hello",
      ts: baseTimestamp,
      from: "inst_test_001",
      to: "cloud",
      payload: {
        supported_versions: ["1"],
        client_type: "desktop",
        client_version: "0.1.0",
        platform: "linux-x86_64",
      },
    });

    const parsed = parseFrame(raw);
    expect(parsed.type).toBe("handshake.hello");
    expect(parsed.from).toBe("inst_test_001");
    if (parsed.type === "handshake.hello") {
      expect(parsed.payload.client_type).toBe("desktop");
    }
  });

  it("accepts valid approval.request envelope", () => {
    const raw = JSON.stringify({
      v: PROTOCOL_VERSION,
      id: "msg_req_001",
      type: "approval.request",
      ts: baseTimestamp,
      from: "inst_test_001",
      to: "dev_mobile_001",
      payload: {
        request_id: "req_001",
        session_id: "sess_001",
        cwd: "/home/user/project",
        tool_name: "Bash",
        summary: "Run build tests",
        tool_input_preview: { command: "cargo test" },
        is_truncated: false,
        action_digest: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        expires_at: baseTimestamp + 60000,
      },
    });

    const parsed = parseFrame(raw);
    expect(parsed.type).toBe("approval.request");
    if (parsed.type === "approval.request") {
      expect(parsed.payload.tool_name).toBe("Bash");
      expect(parsed.payload.action_digest).toHaveLength(64);
    }
  });

  it("accepts valid approval.decision envelope with digital signature", () => {
    const raw = JSON.stringify({
      v: PROTOCOL_VERSION,
      id: "msg_dec_001",
      type: "approval.decision",
      ts: baseTimestamp,
      from: "dev_mobile_001",
      to: "inst_test_001",
      payload: {
        request_id: "req_001",
        session_id: "sess_001",
        action_digest: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        decision: "allow",
        message: null,
        acknowledged_truncation: false,
        decision_ts: baseTimestamp + 1000,
      },
      sig: "dGVzdC1zaWduYXR1cmUtYmFzZTY0",
    });

    const parsed = parseFrame(raw);
    expect(parsed.type).toBe("approval.decision");
    expect(parsed.sig).toBeDefined();
    if (parsed.type === "approval.decision") {
      expect(parsed.payload.decision).toBe("allow");
    }
  });

  it("rejects approval.decision missing digital signature", () => {
    const raw = JSON.stringify({
      v: PROTOCOL_VERSION,
      id: "msg_dec_002",
      type: "approval.decision",
      ts: baseTimestamp,
      from: "dev_mobile_001",
      to: "inst_test_001",
      payload: {
        request_id: "req_001",
        session_id: "sess_001",
        action_digest: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        decision: "allow",
        decision_ts: baseTimestamp + 1000,
      },
      // Missing 'sig'
    });

    expect(() => parseFrame(raw)).toThrowError(ProtocolError);
    try {
      parseFrame(raw);
    } catch (err) {
      expect((err as ProtocolError).code).toBe(ProtocolErrorCode.INVALID_MESSAGE);
    }
  });

  it("rejects unsupported protocol version", () => {
    const raw = JSON.stringify({
      v: "2",
      id: "msg_001",
      type: "desktop.presence",
      ts: baseTimestamp,
      from: "inst_001",
      to: "cloud",
      payload: { status: "online" },
    });

    expect(() => parseFrame(raw)).toThrowError(ProtocolError);
    try {
      parseFrame(raw);
    } catch (err) {
      expect((err as ProtocolError).code).toBe(ProtocolErrorCode.UNSUPPORTED_VERSION);
    }
  });

  it("rejects unknown message type", () => {
    const raw = JSON.stringify({
      v: PROTOCOL_VERSION,
      id: "msg_001",
      type: "arbitrary.remote.command",
      ts: baseTimestamp,
      from: "inst_001",
      to: "dev_001",
      payload: { command: "rm -rf /" },
    });

    expect(() => parseFrame(raw)).toThrowError(ProtocolError);
    try {
      parseFrame(raw);
    } catch (err) {
      expect((err as ProtocolError).code).toBe(ProtocolErrorCode.INVALID_MESSAGE);
      expect((err as ProtocolError).message).toContain("Unknown or unsupported message type");
    }
  });

  it("rejects malformed JSON", () => {
    const raw = "{ not valid json: true, ";
    expect(() => parseFrame(raw)).toThrowError(ProtocolError);
    try {
      parseFrame(raw);
    } catch (err) {
      expect((err as ProtocolError).code).toBe(ProtocolErrorCode.INVALID_MESSAGE);
    }
  });

  it("rejects frame exceeding 64 KiB", () => {
    // Generate an oversized frame (65,537 bytes)
    const padding = "A".repeat(MAX_FRAME_SIZE_BYTES + 1);
    expect(() => parseFrame(padding)).toThrowError(ProtocolError);
    try {
      parseFrame(padding);
    } catch (err) {
      expect((err as ProtocolError).code).toBe(ProtocolErrorCode.PAYLOAD_TOO_LARGE);
    }
  });

  it("rejects missing required envelope fields", () => {
    const raw = JSON.stringify({
      v: PROTOCOL_VERSION,
      type: "desktop.presence",
      // missing id, ts, from, to
    });

    expect(() => parseFrame(raw)).toThrowError(ProtocolError);
    try {
      parseFrame(raw);
    } catch (err) {
      expect((err as ProtocolError).code).toBe(ProtocolErrorCode.INVALID_MESSAGE);
    }
  });

  it("serializes and parses round-trip correctly", () => {
    const original: AnyProtocolEnvelope = {
      v: PROTOCOL_VERSION,
      id: "msg_res_001",
      type: "approval.resolved",
      ts: baseTimestamp,
      from: "inst_001",
      to: "dev_001",
      payload: {
        request_id: "req_001",
        session_id: "sess_001",
        status: "approved",
        resolved_by_device: "dev_001",
        resolved_at: baseTimestamp + 2000,
      },
    };

    const frame = serializeFrame(original);
    const parsed = parseFrame(frame);
    expect(parsed).toEqual(original);
  });
});

describe("RFC 8785 Canonical JSON & Action Digest", () => {
  it("sorts object keys lexicographically regardless of insertion order", () => {
    const objA = { z: 1, a: 2, m: { y: "hello", b: "world" } };
    const objB = { a: 2, m: { b: "world", y: "hello" }, z: 1 };

    const canonA = canonicalizeJson(objA);
    const canonB = canonicalizeJson(objB);

    expect(canonA).toBe('{"a":2,"m":{"b":"world","y":"hello"},"z":1}');
    expect(canonA).toBe(canonB);
  });

  it("computes deterministic SHA-256 action digest", async () => {
    const digest1 = await computeActionDigest({
      tool_name: "Bash",
      tool_input: { command: "npm test", description: "run unit tests" },
      cwd: "/home/user/repo",
    });

    const digest2 = await computeActionDigest({
      tool_name: "Bash",
      tool_input: { description: "run unit tests", command: "npm test" }, // reversed key order
      cwd: "/home/user/repo",
    });

    expect(digest1).toHaveLength(64);
    expect(digest1).toBe(digest2);
  });

  it("verifies authoritative RFC 8785 JCS test vectors", async () => {
    const fs = await import("fs/promises");
    const path = await import("path");
    const rawFixture = await fs.readFile(
      path.resolve(__dirname, "../fixtures/jcs_test_vectors.json"),
      "utf-8"
    );
    const fixture = JSON.parse(rawFixture);

    for (const vec of fixture.jcs_vectors) {
      const canonical = canonicalizeJson(vec.input);
      expect(canonical).toBe(vec.expected_canonical);
    }

    for (const vec of fixture.action_digest_vectors) {
      const canonical = canonicalizeJson({
        cwd: vec.action.cwd,
        tool_input: vec.action.tool_input,
        tool_name: vec.action.tool_name,
      });
      expect(canonical).toBe(vec.expected_canonical);

      const digest = await computeActionDigest({
        tool_name: vec.action.tool_name,
        tool_input: vec.action.tool_input,
        cwd: vec.action.cwd,
      });
      expect(digest).toBe(vec.expected_sha256);
    }
  });

  it("ensures semantically different actions produce distinct digests", async () => {
    const d1 = await computeActionDigest({
      tool_name: "Bash",
      tool_input: { command: "rm -rf /tmp/a" },
      cwd: "/repo/one",
    });

    const d2 = await computeActionDigest({
      tool_name: "Bash",
      tool_input: { command: "rm -rf /tmp/a" },
      cwd: "/repo/two", // different cwd
    });

    const d3 = await computeActionDigest({
      tool_name: "FileEdit", // different tool
      tool_input: { command: "rm -rf /tmp/a" },
      cwd: "/repo/one",
    });

    expect(d1).not.toBe(d2);
    expect(d1).not.toBe(d3);
    expect(d2).not.toBe(d3);
  });
});
