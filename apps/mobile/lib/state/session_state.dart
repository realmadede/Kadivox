import 'package:flutter/foundation.dart';
import '../protocol/models.dart';

/// State of active coding agent sessions running on the desktop.
class SessionState extends ChangeNotifier {
  final Map<String, SessionUpdate> _sessions = {};

  List<SessionUpdate> get sessions => _sessions.values.toList();
  int get count => _sessions.length;

  void handleSessionUpdate(SessionUpdate update) {
    if (update.status == 'terminated') {
      _sessions.remove(update.sessionId);
    } else {
      _sessions[update.sessionId] = update;
    }
    notifyListeners();
  }

  void clear() {
    _sessions.clear();
    notifyListeners();
  }
}
