import 'dart:async';
import 'package:flutter/foundation.dart';
import '../protocol/models.dart';
import '../transport/websocket_client.dart';

enum ApprovalUiStatus {
  pending,
  submitting,
  approved,
  denied,
  expired,
  cancelled,
  interrupted,
  unknown,
}

class ApprovalItem {
  final ApprovalRequestPayload request;
  ApprovalUiStatus status;
  String? submittedDecision;
  bool isSubmitting;
  int? resolvedAt;
  String? resolvedByDevice;

  ApprovalItem({
    required this.request,
    this.status = ApprovalUiStatus.pending,
    this.submittedDecision,
    this.isSubmitting = false,
    this.resolvedAt,
    this.resolvedByDevice,
  });

  /// Monotonic calculation of remaining seconds until expiry.
  int get remainingSeconds {
    final now = DateTime.now().millisecondsSinceEpoch;
    final diffMs = request.expiresAt - now;
    if (diffMs <= 0) return 0;
    return (diffMs / 1000).ceil();
  }

  bool get isExpired {
    if (status == ApprovalUiStatus.expired) return true;
    return remainingSeconds <= 0;
  }

  ApprovalUiStatus get effectiveStatus {
    if (isExpired && status == ApprovalUiStatus.pending) {
      return ApprovalUiStatus.expired;
    }
    return status;
  }

  bool get canDecide => status == ApprovalUiStatus.pending && !isSubmitting && !isExpired;
}

/// State Manager for pending and resolved approval requests.
class ApprovalState extends ChangeNotifier {
  final KadivoxWebSocketClient wsClient;
  final Map<String, ApprovalItem> _items = {};
  Timer? _ticker;

  ApprovalState({required this.wsClient}) {
    // Start 1-second ticker for UI expiration countdown
    _ticker = Timer.periodic(const Duration(seconds: 1), _onTick);
  }

  List<ApprovalItem> get items => _items.values.toList();
  List<ApprovalItem> get pendingItems =>
      _items.values.where((item) => item.status == ApprovalUiStatus.pending && !item.isExpired).toList();
  int get pendingCount => pendingItems.length;

  ApprovalItem? getItem(String requestId) => _items[requestId];

  void _onTick(Timer timer) {
    var changed = false;
    for (final item in _items.values) {
      if (item.status == ApprovalUiStatus.pending && item.remainingSeconds <= 0) {
        item.status = ApprovalUiStatus.expired;
        changed = true;
      }
    }
    if (changed) {
      notifyListeners();
    }
  }

  /// Adds a newly arrived approval request.
  void addRequest(ApprovalRequestPayload request) {
    if (_items.containsKey(request.requestId)) {
      // Duplicate request ID; ignore replay
      return;
    }
    _items[request.requestId] = ApprovalItem(request: request);
    notifyListeners();
  }

  /// Submits an explicit user decision (allow or deny).
  Future<void> submitDecision({
    required String requestId,
    required String decision, // 'allow' or 'deny'
    String? message,
  }) async {
    final item = _items[requestId];
    if (item == null) {
      throw StateError('Approval request not found: $requestId');
    }

    if (!item.canDecide) {
      throw StateError('Request is not in a decidable state (status: ${item.status}, expired: ${item.isExpired})');
    }

    // Safety check: prohibit remote allow if action was truncated
    if (decision == 'allow' && !item.request.canSafelyApproveRemotely) {
      throw StateError('Cannot safely approve this action remotely. Truncated command must be reviewed on desktop.');
    }

    // Single-use guard: lock submission
    item.isSubmitting = true;
    item.status = ApprovalUiStatus.submitting;
    item.submittedDecision = decision;
    notifyListeners();

    try {
      wsClient.sendApprovalDecision(
        requestId: requestId,
        sessionId: item.request.sessionId,
        actionDigest: item.request.actionDigest,
        decision: decision,
        message: message,
        acknowledgedTruncation: item.request.isTruncated,
      );
    } catch (e) {
      item.isSubmitting = false;
      item.status = ApprovalUiStatus.pending;
      notifyListeners();
      rethrow;
    }
  }

  /// Handles authoritative `approval.resolved` event from the desktop via cloud.
  void handleApprovalResolved(ApprovalResolvedPayload payload) {
    final item = _items[payload.requestId];
    if (item == null) {
      // Unrelated resolution event: ignore and do NOT modify active requests
      return;
    }

    item.isSubmitting = false;
    item.resolvedAt = payload.resolvedAt;
    item.resolvedByDevice = payload.resolvedByDevice;

    switch (payload.status) {
      case 'approved':
        item.status = ApprovalUiStatus.approved;
        break;
      case 'denied':
        item.status = ApprovalUiStatus.denied;
        break;
      case 'expired':
        item.status = ApprovalUiStatus.expired;
        break;
      case 'cancelled':
        item.status = ApprovalUiStatus.cancelled;
        break;
      case 'interrupted':
        item.status = ApprovalUiStatus.interrupted;
        break;
      default:
        item.status = ApprovalUiStatus.unknown;
    }

    notifyListeners();
  }

  void clear() {
    _items.clear();
    notifyListeners();
  }

  @override
  void dispose() {
    _ticker?.cancel();
    super.dispose();
  }
}
