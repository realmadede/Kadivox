/// Kadivox Protocol v1 Constants & Error Codes
class ProtocolConstants {
  static const String protocolVersion = '1';

  /// Maximum frame size: 64 KiB. Frames exceeding this must be rejected.
  static const int maxFrameSizeBytes = 64 * 1024;

  /// Heartbeat interval: 30 seconds.
  static const int defaultHeartbeatIntervalMs = 30000;
}

class ProtocolErrorCode {
  static const String invalidMessage = 'INVALID_MESSAGE';
  static const String unsupportedVersion = 'UNSUPPORTED_VERSION';
  static const String payloadTooLarge = 'PAYLOAD_TOO_LARGE';
  static const String internalError = 'INTERNAL_ERROR';
}
