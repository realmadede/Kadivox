import 'dart:convert';
import 'constants.dart';

/// Exception thrown when a protocol message fails validation or framing rules.
class ProtocolException implements Exception {
  final String code;
  final String message;
  final String? requestId;

  ProtocolException(this.code, this.message, [this.requestId]);

  @override
  String toString() => 'ProtocolException($code): $message';
}

/// Standard Kadivox Envelope wrapper for all messages routed via the cloud relay.
class KadivoxEnvelope {
  final String v;
  final String id;
  final String type;
  final int ts;
  final String from;
  final String to;
  final Map<String, dynamic> payload;
  final String? sig;

  KadivoxEnvelope({
    this.v = ProtocolConstants.protocolVersion,
    required this.id,
    required this.type,
    required this.ts,
    required this.from,
    required this.to,
    required this.payload,
    this.sig,
  });

  Map<String, dynamic> toJson() {
    final map = <String, dynamic>{
      'v': v,
      'id': id,
      'type': type,
      'ts': ts,
      'from': from,
      'to': to,
      'payload': payload,
    };
    if (sig != null) {
      map['sig'] = sig;
    }
    return map;
  }

  /// Encodes the envelope to a UTF-8 JSON frame, enforcing the 64 KiB limit.
  String toFrame() {
    final jsonStr = jsonEncode(toJson());
    final byteLength = utf8.encode(jsonStr).length;
    if (byteLength > ProtocolConstants.maxFrameSizeBytes) {
      throw ProtocolException(
        ProtocolErrorCode.payloadTooLarge,
        'Outgoing frame exceeds 64 KiB limit ($byteLength bytes)',
        id,
      );
    }
    return jsonStr;
  }

  /// Parses and validates an incoming raw text frame.
  factory KadivoxEnvelope.fromFrame(String frame) {
    final byteLength = utf8.encode(frame).length;
    if (byteLength > ProtocolConstants.maxFrameSizeBytes) {
      throw ProtocolException(
        ProtocolErrorCode.payloadTooLarge,
        'Incoming frame exceeds 64 KiB limit ($byteLength bytes)',
      );
    }

    dynamic decoded;
    try {
      decoded = jsonDecode(frame);
    } catch (e) {
      throw ProtocolException(
        ProtocolErrorCode.invalidMessage,
        'Malformed JSON frame: $e',
      );
    }

    if (decoded is! Map<String, dynamic>) {
      throw ProtocolException(
        ProtocolErrorCode.invalidMessage,
        'Frame must be a JSON object',
      );
    }

    final v = decoded['v'] as String?;
    if (v == null || v != ProtocolConstants.protocolVersion) {
      throw ProtocolException(
        ProtocolErrorCode.unsupportedVersion,
        "Unsupported protocol version '${v ?? 'missing'}'. Expected '${ProtocolConstants.protocolVersion}'.",
      );
    }

    final id = decoded['id'] as String?;
    final type = decoded['type'] as String?;
    final ts = decoded['ts'] as int?;
    final from = decoded['from'] as String?;
    final to = decoded['to'] as String?;
    final payload = decoded['payload'];

    if (id == null || id.isEmpty) {
      throw ProtocolException(ProtocolErrorCode.invalidMessage, "Missing or empty 'id' field");
    }
    if (type == null || type.isEmpty) {
      throw ProtocolException(ProtocolErrorCode.invalidMessage, "Missing or empty 'type' field");
    }
    if (ts == null) {
      throw ProtocolException(ProtocolErrorCode.invalidMessage, "Missing or null 'ts' field");
    }
    if (from == null || from.isEmpty) {
      throw ProtocolException(ProtocolErrorCode.invalidMessage, "Missing or empty 'from' field");
    }
    if (to == null || to.isEmpty) {
      throw ProtocolException(ProtocolErrorCode.invalidMessage, "Missing or empty 'to' field");
    }
    if (payload is! Map<String, dynamic>) {
      throw ProtocolException(ProtocolErrorCode.invalidMessage, "Payload must be a JSON object");
    }

    return KadivoxEnvelope(
      v: v,
      id: id,
      type: type,
      ts: ts,
      from: from,
      to: to,
      payload: Map<String, dynamic>.from(payload),
      sig: decoded['sig'] as String?,
    );
  }
}
