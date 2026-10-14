/// Connection state representing the live connectivity to Kadivox Cloud Relay.
enum ConnectionStatus {
  disconnected,
  connecting,
  connected,
  reconnecting,
  error,
}

class RelayConnectionState {
  final ConnectionStatus status;
  final String? errorMessage;
  final int? lastHeartbeatTs;
  final int? connectedAtTs;
  final int reconnectAttempt;

  const RelayConnectionState({
    required this.status,
    this.errorMessage,
    this.lastHeartbeatTs,
    this.connectedAtTs,
    this.reconnectAttempt = 0,
  });

  bool get isConnected => status == ConnectionStatus.connected;
  bool get isConnecting => status == ConnectionStatus.connecting;
  bool get isReconnecting => status == ConnectionStatus.reconnecting;
  bool get isDisconnected => status == ConnectionStatus.disconnected;

  RelayConnectionState copyWith({
    ConnectionStatus? status,
    String? errorMessage,
    int? lastHeartbeatTs,
    int? connectedAtTs,
    int? reconnectAttempt,
  }) {
    return RelayConnectionState(
      status: status ?? this.status,
      errorMessage: errorMessage ?? this.errorMessage,
      lastHeartbeatTs: lastHeartbeatTs ?? this.lastHeartbeatTs,
      connectedAtTs: connectedAtTs ?? this.connectedAtTs,
      reconnectAttempt: reconnectAttempt ?? this.reconnectAttempt,
    );
  }
}
