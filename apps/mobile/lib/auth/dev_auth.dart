import 'package:flutter/foundation.dart';
import 'auth_provider.dart';

/// Isolated Development-Only Authentication Provider for Phase 05 Prototype.
///
/// CAUTION: This provider supplies synthetic test credentials to interface with
/// the local Cloudflare relay prototype. It is strictly disabled in release builds.
class DevAuthProvider implements AuthProvider {
  String _deviceId;
  String _installationId;
  String _authToken;
  String _relayHost;
  int _relayPort;

  DevAuthProvider({
    String deviceId = 'dev_mobile_A1',
    String installationId = 'inst_A',
    String authToken = 'token_mobile_A1',
    String relayHost = '127.0.0.1',
    int relayPort = 8787,
  })  : _deviceId = deviceId,
        _installationId = installationId,
        _authToken = authToken,
        _relayHost = relayHost,
        _relayPort = relayPort {
    if (kReleaseMode) {
      throw UnsupportedError('DevAuthProvider is strictly prohibited in release builds.');
    }
  }

  @override
  String get deviceId => _deviceId;

  @override
  String get targetInstallationId => _installationId;

  @override
  String get deviceLabel => 'Dev Companion ($deviceId)';

  @override
  bool get isConfigured => _authToken.isNotEmpty && _installationId.isNotEmpty;

  @override
  Map<String, String> getAuthHeaders() {
    return {
      'Authorization': 'Bearer $_authToken',
      'X-Auth-Token': _authToken,
    };
  }

  /// The WebSocket URL to connect to the local cloud relay.
  String get wsUrl => 'ws://$_relayHost:$_relayPort/ws';

  /// The HTTP URL of the local cloud relay.
  String get httpBaseUrl => 'http://$_relayHost:$_relayPort';

  String get relayHost => _relayHost;
  int get relayPort => _relayPort;

  void updateHost({required String host, int? port}) {
    _relayHost = host;
    if (port != null) _relayPort = port;
  }

  void updateCredentials({
    required String deviceId,
    required String installationId,
    required String authToken,
  }) {
    _deviceId = deviceId;
    _installationId = installationId;
    _authToken = authToken;
  }
}
