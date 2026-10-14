import 'dart:convert';
import 'package:crypto/crypto.dart';

/// RFC 8785 JSON Canonicalization Scheme (JCS) and Action Digest Engine
class CanonicalJson {
  /// Serializes any JSON-compatible object into its canonical JSON string (RFC 8785).
  static String serialize(dynamic value) {
    final buffer = StringBuffer();
    _serializeValue(value, buffer);
    return buffer.toString();
  }

  static void _serializeValue(dynamic value, StringBuffer buffer) {
    if (value == null) {
      buffer.write('null');
    } else if (value is bool) {
      buffer.write(value ? 'true' : 'false');
    } else if (value is num) {
      // Dart num formatting: integers without decimal point, finite doubles
      if (value.isInfinite || value.isNaN) {
        throw ArgumentError('RFC 8785 does not support NaN or Infinity');
      }
      if (value is int || value == value.roundToDouble() && !value.toString().contains('e')) {
        buffer.write(value.toInt().toString());
      } else {
        buffer.write(value.toString());
      }
    } else if (value is String) {
      buffer.write(jsonEncode(value));
    } else if (value is List) {
      buffer.write('[');
      for (var i = 0; i < value.length; i++) {
        if (i > 0) buffer.write(',');
        _serializeValue(value[i], buffer);
      }
      buffer.write(']');
    } else if (value is Map) {
      buffer.write('{');
      // RFC 8785: Keys must be sorted by UTF-16 code units (Dart default String.compareTo)
      final sortedKeys = value.keys.map((k) => k.toString()).toList()..sort();
      for (var i = 0; i < sortedKeys.length; i++) {
        if (i > 0) buffer.write(',');
        final key = sortedKeys[i];
        buffer.write(jsonEncode(key));
        buffer.write(':');
        _serializeValue(value[key], buffer);
      }
      buffer.write('}');
    } else {
      throw ArgumentError('Unsupported type for canonical JSON: ${value.runtimeType}');
    }
  }

  /// Computes the deterministic SHA-256 action digest for a given tool action context.
  ///
  /// Context structure:
  /// {
  ///   "cwd": String,
  ///   "tool_input": Map<String, dynamic>,
  ///   "tool_name": String
  /// }
  static String computeActionDigest({
    required String cwd,
    required String toolName,
    required dynamic toolInput,
  }) {
    final canonicalContext = {
      'cwd': cwd,
      'tool_input': toolInput,
      'tool_name': toolName,
    };
    final canonicalString = serialize(canonicalContext);
    final bytes = utf8.encode(canonicalString);
    final digest = sha256.convert(bytes);
    return digest.toString();
  }

  /// Verifies that a given digest matches the computed SHA-256 of the action context.
  static bool verifyActionDigest({
    required String expectedDigest,
    required String cwd,
    required String toolName,
    required dynamic toolInput,
  }) {
    final computed = computeActionDigest(
      cwd: cwd,
      toolName: toolName,
      toolInput: toolInput,
    );
    return computed.toLowerCase() == expectedDigest.toLowerCase();
  }
}
