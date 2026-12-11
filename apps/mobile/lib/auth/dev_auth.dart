import 'package:flutter/foundation.dart';
import 'auth_provider.dart';

/// Isolated Development-Only Authentication Provider for local development.
///
/// CAUTION: This provider supplies synthetic test credentials to interface with
/// the local Cloudflare relay prototype. It is strictly disabled in release builds.
class DevAuthProvider implements AuthProvider {
  final String _deviceId;
  final String _installationId;
  final String _authToken;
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
  Map<String, String> getAuthHeaders() {
    return {
      'Authorization': 'Bearer $_authToken',
      'X-Auth-Token': _authToken,
    };
  }

  /// The WebSocket URL to connect to the local cloud relay.
  String get wsUrl => 'ws://$_relayHost:$_relayPort/ws';

  String get relayHost => _relayHost;
  int get relayPort => _relayPort;

  void updateHost({required String host, int? port}) {
    _relayHost = host;
    if (port != null) _relayPort = port;
  }
}
