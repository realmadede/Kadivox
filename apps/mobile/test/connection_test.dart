import 'package:flutter_test/flutter_test.dart';
import 'package:kadivox_mobile/auth/dev_auth.dart';
import 'package:kadivox_mobile/transport/connection_state.dart';
import 'package:kadivox_mobile/transport/websocket_client.dart';

void main() {
  group('Connection State & Transport Lifecycle Tests', () {
    late DevAuthProvider auth;

    setUp(() {
      auth = DevAuthProvider(
        deviceId: 'dev_mobile_A1',
        installationId: 'inst_A',
        authToken: 'token_mobile_A1',
      );
    });

    test('initial state is disconnected', () {
      final client = KadivoxWebSocketClient(
        authProvider: auth,
        wsUrl: 'ws://127.0.0.1:8787/ws',
      );

      expect(client.state.status, equals(ConnectionStatus.disconnected));
      expect(client.state.isConnected, isFalse);
      expect(client.state.isConnecting, isFalse);
    });

    test('connection state transitions correctly', () {
      const state = RelayConnectionState(status: ConnectionStatus.disconnected);
      expect(state.isDisconnected, isTrue);

      final connectingState = state.copyWith(status: ConnectionStatus.connecting);
      expect(connectingState.isConnecting, isTrue);
      expect(connectingState.isConnected, isFalse);

      final connectedState = connectingState.copyWith(
        status: ConnectionStatus.connected,
        connectedAtTs: DateTime.now().millisecondsSinceEpoch,
      );
      expect(connectedState.isConnected, isTrue);
      expect(connectedState.isDisconnected, isFalse);

      final reconnectingState = connectedState.copyWith(
        status: ConnectionStatus.reconnecting,
        reconnectAttempt: 2,
      );
      expect(reconnectingState.isReconnecting, isTrue);
      expect(reconnectingState.reconnectAttempt, equals(2));
      expect(reconnectingState.isConnected, isFalse);
    });

    test('unauthorized connection headers are correctly populated', () {
      final headers = auth.getAuthHeaders();
      expect(headers['Authorization'], equals('Bearer token_mobile_A1'));
      expect(headers['X-Auth-Token'], equals('token_mobile_A1'));
    });

    test('connection error does not produce false success state', () {
      const errorState = RelayConnectionState(
        status: ConnectionStatus.disconnected,
        errorMessage: 'HTTP 401 Unauthorized',
      );

      expect(errorState.isConnected, isFalse);
      expect(errorState.errorMessage, contains('401'));
    });

    test('in-place endpoint switch preserves registered protocol callbacks and parses correlation_id', () {
      final client = KadivoxWebSocketClient(
        authProvider: auth,
        wsUrl: 'ws://127.0.0.1:8787/ws',
      );

      String? observedErrorCode;
      String? observedCorrelationId;
      var presenceCallbacks = 0;

      client.onDesktopPresence = (_) {
        presenceCallbacks++;
      };
      client.onErrorResponse = (code, message, correlationId) {
        observedErrorCode = code;
        observedCorrelationId = correlationId;
      };

      // Update endpoint in place (disconnect + update URL without replacing client instance)
      client.disconnect();
      auth.updateHost(host: '10.0.2.2', port: 8787);
      // Verify callback wiring remains bound and error.response reads `correlation_id`
      client.handleRawFrameForTest(
        '{"v":"1","id":"msg_p1","type":"desktop.presence","ts":1776123456789,"from":"inst_A","to":"dev_mobile_A1","payload":{"status":"online","hostname":"fedora-dev","keep_awake_enabled":false,"active_agent_sessions":1}}',
      );
      client.handleRawFrameForTest(
        '{"v":"1","id":"msg_e1","type":"error.response","ts":1776123456790,"from":"inst_A","to":"dev_mobile_A1","payload":{"code":"ACTION_TRUNCATED_BLOCKED","message":"Blocked","correlation_id":"req_trunc_99","retryable":false}}',
      );

      expect(presenceCallbacks, equals(1));
      expect(observedErrorCode, equals('ACTION_TRUNCATED_BLOCKED'));
      expect(observedCorrelationId, equals('req_trunc_99'));

      client.dispose();
    });
  });
}
