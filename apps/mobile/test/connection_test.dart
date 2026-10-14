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
  });
}
