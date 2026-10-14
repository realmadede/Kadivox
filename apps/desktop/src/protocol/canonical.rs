use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CanonicalError {
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

/// Serializes a JSON-serializable value into RFC 8785 Canonical JSON (JCS).
/// - Lexicographically sorts object keys by UTF-16 code units.
/// - Strips whitespace between tokens.
/// - Produces deterministic representation across platforms.
pub fn canonicalize_json<T: serde::Serialize>(value: &T) -> Result<String, CanonicalError> {
    let canonical_bytes = serde_jcs::to_vec(value)?;
    let canonical_str = String::from_utf8(canonical_bytes)
        .map_err(|e| serde_json::Error::io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))?;
    Ok(canonical_str)
}

/// Computes the deterministic SHA-256 action digest for a tool request:
/// action_digest = SHA256(canonical({ tool_name, tool_input, cwd }))
pub fn compute_action_digest(
    tool_name: &str,
    tool_input: &serde_json::Value,
    cwd: &str,
) -> Result<(String, String), CanonicalError> {
    // Construct the canonical authorization context object
    let action_context = serde_json::json!({
        "cwd": cwd,
        "tool_input": tool_input,
        "tool_name": tool_name,
    });

    let canonical_str = canonicalize_json(&action_context)?;

    let mut hasher = Sha256::new();
    hasher.update(canonical_str.as_bytes());
    let hash_result = hasher.finalize();
    let digest_hex = hex::encode(hash_result);

    Ok((digest_hex, canonical_str))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rfc_8785_canonicalization() {
        let obj_a = serde_json::json!({ "z": 1, "a": 2, "m": { "y": "hello", "b": "world" } });
        let obj_b = serde_json::json!({ "a": 2, "m": { "b": "world", "y": "hello" }, "z": 1 });

        let canon_a = canonicalize_json(&obj_a).unwrap();
        let canon_b = canonicalize_json(&obj_b).unwrap();

        assert_eq!(canon_a, r#"{"a":2,"m":{"b":"world","y":"hello"},"z":1}"#);
        assert_eq!(canon_a, canon_b);
    }

    #[test]
    fn test_cross_language_interoperability_vectors() {
        let fixture_raw = include_str!("../../../../packages/protocol/fixtures/jcs_test_vectors.json");
        let fixture: serde_json::Value = serde_json::from_str(fixture_raw).unwrap();

        // 1. Verify JCS vectors
        let jcs_vectors = fixture["jcs_vectors"].as_array().unwrap();
        for vec in jcs_vectors {
            let input = &vec["input"];
            let expected_canonical = vec["expected_canonical"].as_str().unwrap();
            let canonical = canonicalize_json(input).unwrap();
            assert_eq!(canonical, expected_canonical, "Vector {} failed", vec["name"]);
        }

        // 2. Verify Action Digest vectors
        let digest_vectors = fixture["action_digest_vectors"].as_array().unwrap();
        for vec in digest_vectors {
            let tool_name = vec["action"]["tool_name"].as_str().unwrap();
            let tool_input = &vec["action"]["tool_input"];
            let cwd = vec["action"]["cwd"].as_str().unwrap();
            let expected_canonical = vec["expected_canonical"].as_str().unwrap();
            let expected_sha256 = vec["expected_sha256"].as_str().unwrap();

            let (digest, canonical) = compute_action_digest(tool_name, tool_input, cwd).unwrap();
            assert_eq!(canonical, expected_canonical, "Canonical mismatch on {}", vec["name"]);
            assert_eq!(digest, expected_sha256, "Digest mismatch on {}", vec["name"]);
        }
    }

    #[test]
    fn test_action_digest_isolation() {
        let input = serde_json::json!({ "command": "rm -rf /tmp/test" });
        let (d1, _) = compute_action_digest("Bash", &input, "/home/user/repo1").unwrap();
        let (d2, _) = compute_action_digest("Bash", &input, "/home/user/repo2").unwrap();
        let (d3, _) = compute_action_digest("FileEdit", &input, "/home/user/repo1").unwrap();

        assert_ne!(d1, d2, "Different CWD must yield different digest");
        assert_ne!(d1, d3, "Different Tool Name must yield different digest");
    }
}
