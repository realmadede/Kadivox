import 'package:flutter/material.dart';
import 'package:intl/intl.dart';
import '../auth/dev_auth.dart';
import '../state/approval_state.dart';
import '../state/desktop_state.dart';
import '../state/session_state.dart';
import '../theme/tokens.dart';
import '../transport/connection_state.dart';
import '../transport/websocket_client.dart';
import '../widgets/status_badge.dart';
import 'sessions_screen.dart';

class ConnectionScreen extends StatefulWidget {
  final DevAuthProvider devAuth;

  const ConnectionScreen({
    super.key,
    required this.devAuth,
  });

  @override
  State<ConnectionScreen> createState() => _ConnectionScreenState();
}

class _ConnectionScreenState extends State<ConnectionScreen> {
  late KadivoxWebSocketClient _wsClient;
  late DesktopState _desktopState;
  late SessionState _sessionState;
  late ApprovalState _approvalState;

  final TextEditingController _hostController = TextEditingController();
  final TextEditingController _portController = TextEditingController();

  @override
  void initState() {
    super.initState();
    _hostController.text = widget.devAuth.relayHost;
    _portController.text = widget.devAuth.relayPort.toString();

    _desktopState = DesktopState(installationId: widget.devAuth.targetInstallationId);
    _sessionState = SessionState();

    _wsClient = KadivoxWebSocketClient(
      authProvider: widget.devAuth,
      wsUrl: widget.devAuth.wsUrl,
    );

    _approvalState = ApprovalState(wsClient: _wsClient);

    _wsClient.onDesktopPresence = (presence) {
      _desktopState.updatePresence(presence);
    };

    _wsClient.onSessionUpdate = (session) {
      _sessionState.handleSessionUpdate(session);
    };

    _wsClient.onApprovalRequest = (request) {
      _approvalState.addRequest(request);
    };

    _wsClient.onApprovalResolved = (resolved) {
      _approvalState.handleApprovalResolved(resolved);
    };

    _wsClient.onErrorResponse = (code, message, reqId) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Relay error ($code): $message'),
            backgroundColor: KadivoxTokens.dangerBg,
          ),
        );
      }
    };

    // Auto-connect on open
    _wsClient.connect();
  }

  @override
  void dispose() {
    _hostController.dispose();
    _portController.dispose();
    _approvalState.dispose();
    _wsClient.dispose();
    super.dispose();
  }

  void _reconnectWithNewEndpoint() {
    final host = _hostController.text.trim();
    final port = int.tryParse(_portController.text.trim()) ?? 8787;
    widget.devAuth.updateHost(host: host, port: port);

    _wsClient.disconnect();
    _wsClient = KadivoxWebSocketClient(
      authProvider: widget.devAuth,
      wsUrl: widget.devAuth.wsUrl,
    );
    _wsClient.connect();
    setState(() {});
  }

  @override
  Widget build(BuildContext context) {
    return StreamBuilder<RelayConnectionState>(
      stream: _wsClient.stateStream,
      initialData: _wsClient.state,
      builder: (context, snapshot) {
        final connState = snapshot.data ?? _wsClient.state;

        return ListenableBuilder(
          listenable: Listenable.merge([_desktopState, _sessionState, _approvalState]),
          builder: (context, _) {
            final isDesktopActive = connState.isConnected && _desktopState.isOnline;

            return Scaffold(
              appBar: AppBar(
                title: const Text('Desktop Connection'),
                actions: [
                  IconButton(
                    icon: const Icon(Icons.settings_ethernet),
                    tooltip: 'Configure Relay Endpoint',
                    onPressed: _showEndpointDialog,
                  ),
                ],
              ),
              body: SafeArea(
                child: Padding(
                  padding: const EdgeInsets.all(KadivoxTokens.space16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      // Desktop Target Information Card
                      Card(
                        child: Padding(
                          padding: const EdgeInsets.all(KadivoxTokens.space16),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Row(
                                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                                children: [
                                  Text(
                                    _desktopState.hostname,
                                    style: Theme.of(context).textTheme.titleLarge,
                                  ),
                                  _buildStatusBadge(connState),
                                ],
                              ),
                              const SizedBox(height: KadivoxTokens.space8),
                              Text(
                                'Installation ID: ${widget.devAuth.targetInstallationId}',
                                style: Theme.of(context).textTheme.labelSmall,
                              ),
                              Text(
                                'Relay Endpoint: ${widget.devAuth.wsUrl}',
                                style: Theme.of(context).textTheme.labelSmall,
                              ),
                              const Divider(height: 24),
                              _buildLastSeenRow(),
                            ],
                          ),
                        ),
                      ),
                      const SizedBox(height: KadivoxTokens.space16),

                      // Offline or Diagnostics Banner
                      if (!isDesktopActive)
                        Container(
                          padding: const EdgeInsets.all(KadivoxTokens.space12),
                          decoration: BoxDecoration(
                            color: KadivoxTokens.darkSurfaceElevated,
                            borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
                            border: Border.all(color: KadivoxTokens.darkBorder),
                          ),
                          child: Row(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Icon(
                                connState.isConnected
                                    ? Icons.desktop_access_disabled
                                    : Icons.wifi_off_outlined,
                                color: KadivoxTokens.warningAmber,
                                size: 20,
                              ),
                              const SizedBox(width: 10),
                              Expanded(
                                child: Text(
                                  connState.isConnected
                                      ? 'Relay connected, but desktop daemon is offline. Ensure `cargo run` in apps/desktop is running.'
                                      : 'Connecting to Cloud Relay at ${widget.devAuth.wsUrl}... If on Android emulator, use host 10.0.2.2.',
                                  style: Theme.of(context).textTheme.bodyMedium?.copyWith(fontSize: 13),
                                ),
                              ),
                            ],
                          ),
                        ),

                      const Spacer(),

                      // Active Agent Sessions Button
                      ElevatedButton.icon(
                        key: const Key('view_sessions_button'),
                        style: ElevatedButton.styleFrom(
                          backgroundColor: KadivoxTokens.primaryBlue,
                          foregroundColor: Colors.white,
                        ),
                        icon: const Icon(Icons.code),
                        label: Text('Agent Sessions (${_sessionState.count})'),
                        onPressed: () {
                          Navigator.of(context).push(
                            MaterialPageRoute(
                              builder: (context) => SessionsScreen(
                                desktopState: _desktopState,
                                sessionState: _sessionState,
                                approvalState: _approvalState,
                              ),
                            ),
                          );
                        },
                      ),
                      const SizedBox(height: KadivoxTokens.space8),

                      // Reconnect / Disconnect Button
                      OutlinedButton(
                        onPressed: () {
                          if (connState.isConnected) {
                            _wsClient.disconnect();
                          } else {
                            _wsClient.connect();
                          }
                        },
                        child: Text(connState.isConnected ? 'Disconnect' : 'Reconnect'),
                      ),
                    ],
                  ),
                ),
              ),
            );
          },
        );
      },
    );
  }

  Widget _buildStatusBadge(RelayConnectionState connState) {
    if (connState.isConnecting) {
      return const StatusBadge(label: 'Connecting...', variant: BadgeVariant.pending);
    }
    if (connState.isReconnecting) {
      return StatusBadge(
        label: 'Reconnecting (${connState.reconnectAttempt})...',
        variant: BadgeVariant.warning,
      );
    }
    if (connState.isConnected) {
      if (_desktopState.isOnline) {
        return const StatusBadge(label: 'Connected', variant: BadgeVariant.online);
      }
      return const StatusBadge(label: 'Desktop Offline', variant: BadgeVariant.offline);
    }
    return const StatusBadge(label: 'Disconnected', variant: BadgeVariant.offline);
  }

  Widget _buildLastSeenRow() {
    final lastSeen = _desktopState.lastSeenTs;
    final text = lastSeen != null
        ? DateFormat('HH:mm:ss').format(DateTime.fromMillisecondsSinceEpoch(lastSeen))
        : 'Never';

    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        const Text('Last Confirmed Heartbeat:'),
        Text(
          text,
          style: const TextStyle(fontWeight: FontWeight.w600, fontFamily: 'monospace'),
        ),
      ],
    );
  }

  void _showEndpointDialog() {
    showDialog(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Relay Connection Endpoint'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: _hostController,
              decoration: const InputDecoration(
                labelText: 'Host IP / Hostname',
                hintText: '127.0.0.1 or 10.0.2.2',
              ),
            ),
            const SizedBox(height: 12),
            TextField(
              controller: _portController,
              keyboardType: TextInputType.number,
              decoration: const InputDecoration(
                labelText: 'Port',
                hintText: '8787',
              ),
            ),
            const SizedBox(height: 12),
            Row(
              children: [
                TextButton(
                  onPressed: () => _hostController.text = '127.0.0.1',
                  child: const Text('Host (127.0.0.1)'),
                ),
                TextButton(
                  onPressed: () => _hostController.text = '10.0.2.2',
                  child: const Text('Emulator (10.0.2.2)'),
                ),
              ],
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(),
            child: const Text('Cancel'),
          ),
          ElevatedButton(
            onPressed: () {
              Navigator.of(context).pop();
              _reconnectWithNewEndpoint();
            },
            child: const Text('Apply & Reconnect'),
          ),
        ],
      ),
    );
  }
}
