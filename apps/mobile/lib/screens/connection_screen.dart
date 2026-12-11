import 'dart:async';
import 'package:flutter/material.dart';
import 'package:intl/intl.dart';
import '../auth/dev_auth.dart';
import '../state/approval_state.dart';
import '../state/desktop_state.dart';
import '../state/session_state.dart';
import '../theme/theme.dart';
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
  late final KadivoxWebSocketClient _wsClient;
  late final DesktopState _desktopState;
  late final SessionState _sessionState;
  late final ApprovalState _approvalState;
  StreamSubscription<RelayConnectionState>? _connSubscription;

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

    _connSubscription = _wsClient.stateStream.listen((connState) {
      if (!connState.isConnected) {
        _desktopState.markOffline();
      }
    });

    _wsClient.onDesktopPresence = (presence) {
      _desktopState.updatePresence(presence);
      if (!presence.isOnline) {
        _sessionState.clear();
        _approvalState.handleDesktopOffline();
      }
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

    _wsClient.onErrorResponse = (code, message, correlationId) {
      _approvalState.handleErrorResponse(code, message, correlationId);
      if (mounted) {
        final palette = KadivoxPalette.of(context);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Relay notice ($code): $message'),
            backgroundColor: palette.dangerSurface,
          ),
        );
      }
    };

    // Auto-connect on open
    _wsClient.connect();
  }

  @override
  void dispose() {
    _connSubscription?.cancel();
    _hostController.dispose();
    _portController.dispose();
    _approvalState.dispose();
    _wsClient.dispose();
    super.dispose();
  }

  Future<void> _reconnectWithNewEndpoint() async {
    final host = _hostController.text.trim();
    final port = int.tryParse(_portController.text.trim()) ?? 8787;
    if (host.isEmpty) return;

    widget.devAuth.updateHost(host: host, port: port);
    _desktopState.markOffline();
    setState(() {});
    await _wsClient.reconnectWithUrl(widget.devAuth.wsUrl);
  }

  @override
  Widget build(BuildContext context) {
    final palette = KadivoxPalette.of(context);
    final textTheme = Theme.of(context).textTheme;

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
                    icon: const Icon(Icons.tune_outlined),
                    tooltip: 'Relay Endpoint Settings',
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
                      // Workstation Status Card
                      Card(
                        child: Padding(
                          padding: const EdgeInsets.all(KadivoxTokens.space16),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Row(
                                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                                children: [
                                  Expanded(
                                    child: Text(
                                      _desktopState.hostname,
                                      style: textTheme.titleLarge,
                                      overflow: TextOverflow.ellipsis,
                                    ),
                                  ),
                                  const SizedBox(width: 8),
                                  _buildStatusBadge(connState),
                                ],
                              ),
                              const SizedBox(height: KadivoxTokens.space12),
                              Text(
                                'Installation ID: ${widget.devAuth.targetInstallationId}',
                                style: textTheme.labelSmall?.copyWith(fontFamily: 'monospace'),
                              ),
                              const SizedBox(height: 4),
                              Text(
                                'Relay Endpoint: ${_wsClient.wsUrl}',
                                style: textTheme.labelSmall?.copyWith(fontFamily: 'monospace'),
                              ),
                              const Padding(
                                padding: EdgeInsets.symmetric(vertical: KadivoxTokens.space12),
                                child: Divider(height: 1),
                              ),
                              _buildLastSeenRow(palette),
                            ],
                          ),
                        ),
                      ),
                      const SizedBox(height: KadivoxTokens.space16),

                      // Guidance Banner when Relay or Workstation is Offline
                      if (!isDesktopActive)
                        Container(
                          padding: const EdgeInsets.all(KadivoxTokens.space12),
                          decoration: BoxDecoration(
                            color: palette.surfaceElevated,
                            borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
                            border: Border.all(color: palette.border),
                          ),
                          child: Row(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Icon(
                                connState.isConnected
                                    ? Icons.desktop_access_disabled_outlined
                                    : Icons.wifi_off_outlined,
                                color: palette.warningFg,
                                size: 19,
                              ),
                              const SizedBox(width: 10),
                              Expanded(
                                child: Text(
                                  connState.isConnected
                                      ? 'Relay connected. Waiting for Kadivox Desktop on your workstation to report online presence.'
                                      : 'Reaching relay at ${_wsClient.wsUrl}. Use 10.0.2.2 in endpoint settings when testing from an Android emulator.',
                                  style: textTheme.bodyMedium?.copyWith(fontSize: 13),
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
                          backgroundColor: palette.primary,
                          foregroundColor: Colors.white,
                        ),
                        icon: const Icon(Icons.terminal_outlined, size: 19),
                        label: Text('Agent Sessions (${_sessionState.count})'),
                        onPressed: () {
                          Navigator.of(context).push(
                            MaterialPageRoute<void>(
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
      return const StatusBadge(label: 'Connecting', variant: BadgeVariant.pending);
    }
    if (connState.isReconnecting) {
      return StatusBadge(
        label: 'Retrying (${connState.reconnectAttempt})',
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

  Widget _buildLastSeenRow(KadivoxPalette palette) {
    final lastSeen = _desktopState.lastSeenTs;
    final text = lastSeen != null
        ? DateFormat('HH:mm:ss').format(DateTime.fromMillisecondsSinceEpoch(lastSeen))
        : 'Awaiting signal';

    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Text(
          'Last Workstation Signal',
          style: TextStyle(color: palette.textSecondary, fontSize: 13),
        ),
        Text(
          text,
          style: TextStyle(
            color: palette.textPrimary,
            fontSize: 13,
            fontWeight: FontWeight.w600,
            fontFamily: 'monospace',
            fontFeatures: const [FontFeature.tabularFigures()],
          ),
        ),
      ],
    );
  }

  void _showEndpointDialog() {
    showDialog<void>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: const Text('Relay Endpoint'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: _hostController,
              decoration: const InputDecoration(
                labelText: 'Host IP or Hostname',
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
                  child: const Text('Local (127.0.0.1)'),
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
            onPressed: () => Navigator.of(dialogContext).pop(),
            child: const Text('Cancel'),
          ),
          ElevatedButton(
            onPressed: () {
              Navigator.of(dialogContext).pop();
              _reconnectWithNewEndpoint();
            },
            child: const Text('Apply & Reconnect'),
          ),
        ],
      ),
    );
  }
}
