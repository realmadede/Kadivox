/// Kadivox Protocol v1 Constants & Error Codes
class ProtocolConstants {
  static const String protocolVersion = '1';

  /// Maximum frame size: 64 KiB. Frames exceeding this must be rejected.
  static const int maxFrameSizeBytes = 64 * 1024;

  /// Maximum tool input preview size: 4 KiB.
  static const int maxToolInputPreviewBytes = 4 * 1024;

  /// Maximum preview lines before truncation: 50 lines.
  static const int maxToolInputPreviewLines = 50;

  /// Maximum characters allowed for high-level summary.
  static const int maxSummaryChars = 256;

  /// Standard approval request timeout: 90 seconds.
  static const int defaultRequestTimeoutMs = 90000;
  static const int defaultApprovalTimeoutMs = 90000;

  /// Heartbeat interval: 30 seconds.
  static const int defaultHeartbeatIntervalMs = 30000;
}

class ProtocolErrorCode {
  static const String authRequired = 'AUTH_REQUIRED';
  static const String authInvalidToken = 'AUTH_INVALID_TOKEN';
  static const String authUnauthorizedSender = 'AUTH_UNAUTHORIZED_SENDER';
  static const String crossInstallationForbidden = 'CROSS_INSTALLATION_FORBIDDEN';
  static const String invalidMessage = 'INVALID_MESSAGE';
  static const String unsupportedVersion = 'UNSUPPORTED_VERSION';
  static const String payloadTooLarge = 'PAYLOAD_TOO_LARGE';
  static const String destinationUnreachable = 'DESTINATION_UNREACHABLE';
  static const String requestExpired = 'REQUEST_EXPIRED';
  static const String internalError = 'INTERNAL_ERROR';
}
