/// Abstract authentication contract for Kadivox Mobile.
///
/// In Phase 05, [DevAuthProvider] provides short-lived synthetic credentials for development.
/// In Phase 06, this interface will be implemented by hardware-backed device signing keys
/// and transcript-bound SAS pairing verification.
abstract class AuthProvider {
  /// Unique device identifier registered for this mobile installation (e.g. dev_0193...).
  String get deviceId;

  /// Installation ID of the paired desktop workstation (e.g. inst_0193...).
  String get targetInstallationId;

  /// Returns HTTP headers required for WebSocket authentication.
  Map<String, String> getAuthHeaders();
}
