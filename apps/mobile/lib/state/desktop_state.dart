import 'package:flutter/foundation.dart';
import '../protocol/models.dart';

/// State of the connected Desktop Workstation.
class DesktopState extends ChangeNotifier {
  final String installationId;
  DesktopPresence? _presence;
  int? _lastSeenTs;

  DesktopState({required this.installationId});

  DesktopPresence? get presence => _presence;
  bool get isOnline => _presence?.isOnline ?? false;
  String get hostname => _presence?.hostname ?? 'Workstation ($installationId)';
  bool get keepAwakeEnabled => _presence?.keepAwakeEnabled ?? false;
  int get activeAgentSessions => _presence?.activeAgentSessions ?? 0;
  int? get lastSeenTs => _lastSeenTs;

  void updatePresence(DesktopPresence presence) {
    _presence = presence;
    _lastSeenTs = DateTime.now().millisecondsSinceEpoch;
    notifyListeners();
  }

  void markOffline() {
    if (_presence != null) {
      _presence = DesktopPresence(
        status: 'offline',
        hostname: _presence?.hostname,
        keepAwakeEnabled: false,
        activeAgentSessions: 0,
      );
      _lastSeenTs = DateTime.now().millisecondsSinceEpoch;
      notifyListeners();
    }
  }
}
