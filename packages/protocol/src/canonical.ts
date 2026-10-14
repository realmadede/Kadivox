/**
 * RFC 8785 JSON Canonicalization Scheme (JCS) and Action Digest Computation
 */

/**
 * Deterministically canonicalizes a JSON-serializable value per RFC 8785.
 * - Object keys are sorted lexicographically by Unicode code points.
 * - No whitespace between tokens.
 * - Primitives and arrays maintain deterministic representation.
 */
export function canonicalizeJson(value: unknown): string {
  if (value === null || typeof value !== "object") {
    return JSON.stringify(value);
  }

  if (Array.isArray(value)) {
    const items = value.map((item) => canonicalizeJson(item));
    return `[${items.join(",")}]`;
  }

  const obj = value as Record<string, unknown>;
  const sortedKeys = Object.keys(obj).sort((a, b) => {
    // Unicode code point comparison
    const aLen = a.length;
    const bLen = b.length;
    const minLen = Math.min(aLen, bLen);
    for (let i = 0; i < minLen; i++) {
      const aCode = a.charCodeAt(i);
      const bCode = b.charCodeAt(i);
      if (aCode !== bCode) {
        return aCode - bCode;
      }
    }
    return aLen - bLen;
  });

  const entries: string[] = [];
  for (const key of sortedKeys) {
    const val = obj[key];
    if (val !== undefined && typeof val !== "function" && typeof val !== "symbol") {
      entries.push(`${JSON.stringify(key)}:${canonicalizeJson(val)}`);
    }
  }

  return `{${entries.join(",")}}`;
}

/**
 * Computes the canonical SHA-256 action digest for a tool request:
 * action_digest = SHA256(canonical({ tool_name, tool_input, cwd }))
 *
 * Compatible with Node.js and Web Cryptography API (Cloudflare Workers / browsers).
 */
export async function computeActionDigest(params: {
  tool_name: string;
  tool_input: Record<string, unknown>;
  cwd: string;
}): Promise<string> {
  const canonicalString = canonicalizeJson({
    cwd: params.cwd,
    tool_input: params.tool_input,
    tool_name: params.tool_name,
  });

  const encoder = new TextEncoder();
  const data = encoder.encode(canonicalString);

  // Use globalThis.crypto (works in Cloudflare Workers and Node.js >= 19)
  const hashBuffer = await globalThis.crypto.subtle.digest("SHA-256", data);
  const hashArray = Array.from(new Uint8Array(hashBuffer));
  return hashArray.map((b) => b.toString(16).padStart(2, "0")).join("");
}
