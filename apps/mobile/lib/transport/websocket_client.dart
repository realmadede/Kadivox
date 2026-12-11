import 'dart:async';
import 'dart:math';
import 'package:flutter/foundation.dart';
import 'package:uuid/uuid.dart';
import 'package:web_socket_channel/io.dart';
import 'package:web_socket_channel/web_socket_channel.dart';

import '../auth/auth_provider.dart';
import '../protocol/constants.dart';
import '../protocol/envelope.dart';
import '../protocol/models.dart';
import 'connection_state.dart';

/// Callback signatures for incoming protocol messages.
typedef DesktopPresenceCallback = void Function(DesktopPresence presence);
typedef SessionUpdateCallback = void Function(SessionUpdate session);
typedef ApprovalRequestCallback = void Function(ApprovalRequestPayload request);
typedef ApprovalResolvedCallback = void Function(ApprovalResolvedPayload resolved);
typedef ErrorResponseCallback = void Function(String code, String message, String? correlationId);

/// Production-ready WebSocket Transport client for Kadivox Mobile.
///
/// Implements Kadivox Protocol v1 contracts, handshake negotiation,
/// authenticated headers, bounded frames, in-place endpoint switching,
/// and exponential backoff reconnection.
class KadivoxWebSocketClient {
  final AuthProvider authProvider;
  String _wsUrl;
  final _uuid = const Uuid();

  WebSocketChannel? _channel;
  StreamSubscription<dynamic>? _subscription;
  Timer? _reconnectTimer;

  bool _isDisposed = false;
  bool _manualDisconnect = false;
  int _reconnectAttempts = 0;

  RelayConnectionState _state = const RelayConnectionState(status: ConnectionStatus.disconnected);
  final _stateController = StreamController<RelayConnectionState>.broadcast();

  // Protocol event callbacks
  DesktopPresenceCallback? onDesktopPresence;
  SessionUpdateCallback? onSessionUpdate;
  ApprovalRequestCallback? onApprovalRequest;
  ApprovalResolvedCallback? onApprovalResolved;
  ErrorResponseCallback? onErrorResponse;

  KadivoxWebSocketClient({
    required this.authProvider,
    required String wsUrl,
  }) : _wsUrl = wsUrl;

  String get wsUrl => _wsUrl;
  RelayConnectionState get state => _state;
  Stream<RelayConnectionState> get stateStream => _stateController.stream;

  void _updateState(RelayConnectionState newState) {
    _state = newState;
    if (!_stateController.isClosed) {
      _stateController.add(_state);
    }
  }

  /// Updates the relay endpoint URL and reconnects in place without dropping
  /// registered protocol callbacks, stream subscribers, or ApprovalState bindings.
  Future<void> reconnectWithUrl(String newWsUrl) async {
    if (_isDisposed) return;
    _wsUrl = newWsUrl;
    _manualDisconnect = true;
    _reconnectTimer?.cancel();
    await _subscription?.cancel();
    _subscription = null;
    await _channel?.sink.close();
    _channel = null;
    _reconnectAttempts = 0;
    _updateState(const RelayConnectionState(status: ConnectionStatus.disconnected));
    await connect();
  }

  /// Initiates connection to the cloud relay.
  Future<void> connect() async {
    if (_isDisposed) return;
    _manualDisconnect = false;
    _reconnectTimer?.cancel();

    _updateState(_state.copyWith(
      status: _reconnectAttempts > 0 ? ConnectionStatus.reconnecting : ConnectionStatus.connecting,
      errorMessage: null,
      reconnectAttempt: _reconnectAttempts,
    ));

    try {
      final headers = authProvider.getAuthHeaders();
      final uri = Uri.parse(_wsUrl);

      // Use IOWebSocketChannel to support custom headers on mobile platforms
      _channel = IOWebSocketChannel.connect(
        uri,
        headers: headers,
        pingInterval: const Duration(
          seconds: ProtocolConstants.defaultHeartbeatIntervalMs ~/ 1000,
        ),
      );

      _subscription = _channel!.stream.listen(
        _onMessage,
        onError: _onError,
        onDone: _onDone,
        cancelOnError: true,
      );

      // Send protocol handshake hello
      _sendHandshakeHello();
    } catch (e) {
      _onError(e);
    }
  }

  void _sendHandshakeHello() {
    final helloEnvelope = KadivoxEnvelope(
      id: _uuid.v4(),
      type: 'handshake.hello',
      ts: DateTime.now().millisecondsSinceEpoch,
      from: authProvider.deviceId,
      to: 'cloud',
      payload: {
        'supported_versions': [ProtocolConstants.protocolVersion],
        'client_type': 'mobile',
        'client_version': '0.1.0',
        'platform': defaultTargetPlatform.name,
      },
    );

    sendEnvelope(helloEnvelope);
  }

  void _onMessage(dynamic rawData) {
    if (rawData is! String) {
      // Binary WebSocket frames are not supported in Protocol v1
      return;
    }

    try {
      final envelope = KadivoxEnvelope.fromFrame(rawData);

      // Dispatch by protocol message type
      switch (envelope.type) {
        case 'handshake.welcome':
          _handleHandshakeWelcome(envelope);
          break;

        case 'desktop.presence':
          if (onDesktopPresence != null) {
            onDesktopPresence!(DesktopPresence.fromJson(envelope.payload));
          }
          break;

        case 'session.update':
          if (onSessionUpdate != null) {
            onSessionUpdate!(SessionUpdate.fromJson(envelope.payload));
          }
          break;

        case 'approval.request':
          if (onApprovalRequest != null) {
            onApprovalRequest!(ApprovalRequestPayload.fromJson(envelope.payload));
          }
          break;

        case 'approval.resolved':
          if (onApprovalResolved != null) {
            onApprovalResolved!(ApprovalResolvedPayload.fromJson(envelope.payload));
          }
          break;

        case 'error.response':
          final code =
              envelope.payload['code'] as String? ?? ProtocolErrorCode.internalError;
          final message = envelope.payload['message'] as String? ?? 'Relay error';
          final correlationId =
              (envelope.payload['correlation_id'] ?? envelope.payload['request_id'])
                  as String?;
          if (onErrorResponse != null) {
            onErrorResponse!(code, message, correlationId);
          }
          break;

        default:
          debugPrint('Unhandled protocol message type: ${envelope.type}');
      }
    } catch (e) {
      debugPrint('Failed to parse incoming frame: $e');
    }
  }

  /// Exposed strictly for unit testing frame routing without live network sockets.
  @visibleForTesting
  void handleRawFrameForTest(String rawFrame) {
    _onMessage(rawFrame);
  }

  /// Exposed strictly for unit testing transport disconnection transitions.
  @visibleForTesting
  void simulateDisconnectionForTest([String? errorMessage]) {
    _manualDisconnect = true;
    _handleDisconnection(errorMessage);
  }

  void _handleHandshakeWelcome(KadivoxEnvelope welcome) {
    _reconnectAttempts = 0;
    _updateState(RelayConnectionState(
      status: ConnectionStatus.connected,
      connectedAtTs: DateTime.now().millisecondsSinceEpoch,
      lastHeartbeatTs: DateTime.now().millisecondsSinceEpoch,
      reconnectAttempt: 0,
    ));
  }

  void _onError(dynamic error) {
    debugPrint('WebSocket transport error: $error');
    _handleDisconnection(error.toString());
  }

  void _onDone() {
    debugPrint('WebSocket closed');
    _handleDisconnection(null);
  }

  void _handleDisconnection(String? error) {
    _subscription?.cancel();
    _subscription = null;
    _channel = null;

    if (_manualDisconnect || _isDisposed) {
      _updateState(RelayConnectionState(
        status: ConnectionStatus.disconnected,
        errorMessage: error,
      ));
      return;
    }

    _reconnectAttempts++;
    _updateState(RelayConnectionState(
      status: ConnectionStatus.reconnecting,
      errorMessage: error,
      reconnectAttempt: _reconnectAttempts,
    ));

    _scheduleReconnect();
  }

  void _scheduleReconnect() {
    _reconnectTimer?.cancel();

    // Exponential backoff with jitter: min 1s, max 30s
    final exp = min(_reconnectAttempts, 5);
    final baseDelayMs = (pow(2, exp) * 500).toInt(); // 1s, 2s, 4s, 8s, 16s
    final jitterMs = Random().nextInt(500);
    final delayMs = min(baseDelayMs + jitterMs, 30000);

    _reconnectTimer = Timer(Duration(milliseconds: delayMs), () {
      if (!_manualDisconnect && !_isDisposed) {
        connect();
      }
    });
  }

  /// Sends a validated KadivoxEnvelope over the WebSocket.
  void sendEnvelope(KadivoxEnvelope envelope) {
    if (_channel == null) {
      throw StateError('Cannot send envelope: WebSocket is not connected.');
    }
    final frame = envelope.toFrame();
    _channel!.sink.add(frame);
  }

  /// Sends an explicit user approval decision to the Desktop via Cloud Relay.
  void sendApprovalDecision({
    required String requestId,
    required String sessionId,
    required String actionDigest,
    required String decision, // 'allow' or 'deny'
    String? message,
    bool acknowledgedTruncation = false,
  }) {
    final decisionPayload = ApprovalDecisionPayload(
      requestId: requestId,
      sessionId: sessionId,
      actionDigest: actionDigest,
      decision: decision,
      message: message,
      acknowledgedTruncation: acknowledgedTruncation,
      decisionTs: DateTime.now().millisecondsSinceEpoch,
    );

    final envelope = KadivoxEnvelope(
      id: _uuid.v4(),
      type: 'approval.decision',
      ts: DateTime.now().millisecondsSinceEpoch,
      from: authProvider.deviceId,
      to: authProvider.targetInstallationId,
      payload: decisionPayload.toJson(),
      sig: 'dev_test_sig', // Phase 06 replaces with hardware-backed Ed25519 signature
    );

    sendEnvelope(envelope);
  }

  /// Manually disconnects the WebSocket client and suppresses reconnection.
  void disconnect() {
    _manualDisconnect = true;
    _reconnectTimer?.cancel();
    _subscription?.cancel();
    _subscription = null;
    _channel?.sink.close();
    _channel = null;
    _updateState(const RelayConnectionState(status: ConnectionStatus.disconnected));
  }

  void dispose() {
    _isDisposed = true;
    disconnect();
    _stateController.close();
  }
}
