/// Protocol payload data models for Kadivox Protocol v1.
library;

class DesktopPresence {
  final String status;
  final String? hostname;
  final bool keepAwakeEnabled;
  final int activeAgentSessions;

  DesktopPresence({
    required this.status,
    this.hostname,
    this.keepAwakeEnabled = false,
    this.activeAgentSessions = 0,
  });

  bool get isOnline => status == 'online';

  factory DesktopPresence.fromJson(Map<String, dynamic> json) {
    return DesktopPresence(
      status: json['status'] as String? ?? 'unknown',
      hostname: json['hostname'] as String?,
      keepAwakeEnabled: json['keep_awake_enabled'] as bool? ?? false,
      activeAgentSessions: (json['active_agent_sessions'] as num?)?.toInt() ?? 0,
    );
  }

  Map<String, dynamic> toJson() => {
    'status': status,
    'hostname': hostname,
    'keep_awake_enabled': keepAwakeEnabled,
    'active_agent_sessions': activeAgentSessions,
  };
}

class SessionUpdate {
  final String sessionId;
  final String agentType;
  final String cwd;
  final String status;
  final int? lastActivityTs;
  final String? activeTool;

  SessionUpdate({
    required this.sessionId,
    required this.agentType,
    required this.cwd,
    required this.status,
    this.lastActivityTs,
    this.activeTool,
  });

  factory SessionUpdate.fromJson(Map<String, dynamic> json) {
    return SessionUpdate(
      sessionId: json['session_id'] as String? ?? '',
      agentType: json['agent_type'] as String? ?? 'unknown',
      cwd: json['cwd'] as String? ?? '',
      status: json['status'] as String? ?? 'idle',
      lastActivityTs: (json['last_activity_ts'] as num?)?.toInt(),
      activeTool: json['active_tool'] as String?,
    );
  }

  Map<String, dynamic> toJson() => {
    'session_id': sessionId,
    'agent_type': agentType,
    'cwd': cwd,
    'status': status,
    'last_activity_ts': lastActivityTs,
    'active_tool': activeTool,
  };
}

class TruncationMetadata {
  final int originalSizeBytes;
  final int previewSizeBytes;
  final int originalLines;
  final int previewLines;

  TruncationMetadata({
    required this.originalSizeBytes,
    required this.previewSizeBytes,
    required this.originalLines,
    required this.previewLines,
  });

  factory TruncationMetadata.fromJson(Map<String, dynamic> json) {
    return TruncationMetadata(
      originalSizeBytes: (json['original_size_bytes'] as num?)?.toInt() ?? 0,
      previewSizeBytes: (json['preview_size_bytes'] as num?)?.toInt() ?? 0,
      originalLines: (json['original_lines'] as num?)?.toInt() ?? 0,
      previewLines: (json['preview_lines'] as num?)?.toInt() ?? 0,
    );
  }

  Map<String, dynamic> toJson() => {
    'original_size_bytes': originalSizeBytes,
    'preview_size_bytes': previewSizeBytes,
    'original_lines': originalLines,
    'preview_lines': previewLines,
  };
}

class ApprovalRequestPayload {
  final String requestId;
  final String sessionId;
  final String cwd;
  final String toolName;
  final String summary;
  final dynamic toolInputPreview;
  final bool isTruncated;
  final TruncationMetadata? truncation;
  final String actionDigest;
  final int expiresAt;
  final List<dynamic>? permissionSuggestions;

  ApprovalRequestPayload({
    required this.requestId,
    required this.sessionId,
    required this.cwd,
    required this.toolName,
    required this.summary,
    required this.toolInputPreview,
    this.isTruncated = false,
    this.truncation,
    required this.actionDigest,
    required this.expiresAt,
    this.permissionSuggestions,
  });

  factory ApprovalRequestPayload.fromJson(Map<String, dynamic> json) {
    TruncationMetadata? trunc;
    if (json['truncation'] is Map<String, dynamic>) {
      trunc = TruncationMetadata.fromJson(json['truncation'] as Map<String, dynamic>);
    }

    return ApprovalRequestPayload(
      requestId: json['request_id'] as String? ?? '',
      sessionId: json['session_id'] as String? ?? '',
      cwd: json['cwd'] as String? ?? '',
      toolName: json['tool_name'] as String? ?? '',
      summary: json['summary'] as String? ?? '',
      toolInputPreview: json['tool_input_preview'],
      isTruncated: json['is_truncated'] as bool? ?? false,
      truncation: trunc,
      actionDigest: json['action_digest'] as String? ?? '',
      expiresAt: (json['expires_at'] as num?)?.toInt() ?? 0,
      permissionSuggestions: json['permission_suggestions'] as List<dynamic>?,
    );
  }

  Map<String, dynamic> toJson() => {
    'request_id': requestId,
    'session_id': sessionId,
    'cwd': cwd,
    'tool_name': toolName,
    'summary': summary,
    'tool_input_preview': toolInputPreview,
    'is_truncated': isTruncated,
    if (truncation != null) 'truncation': truncation!.toJson(),
    'action_digest': actionDigest,
    'expires_at': expiresAt,
    if (permissionSuggestions != null) 'permission_suggestions': permissionSuggestions,
  };

  /// Returns true if this request can be safely reviewed and approved remotely.
  /// If it is a Bash command that was truncated, safe remote review is prohibited.
  bool get canSafelyApproveRemotely {
    if (isTruncated && toolName.toLowerCase() == 'bash') {
      return false;
    }
    return true;
  }
}

class ApprovalDecisionPayload {
  final String requestId;
  final String sessionId;
  final String actionDigest;
  final String decision; // 'allow' or 'deny'
  final String? message;
  final bool acknowledgedTruncation;
  final int decisionTs;

  ApprovalDecisionPayload({
    required this.requestId,
    required this.sessionId,
    required this.actionDigest,
    required this.decision,
    this.message,
    this.acknowledgedTruncation = false,
    required this.decisionTs,
  });

  factory ApprovalDecisionPayload.fromJson(Map<String, dynamic> json) {
    return ApprovalDecisionPayload(
      requestId: json['request_id'] as String? ?? '',
      sessionId: json['session_id'] as String? ?? '',
      actionDigest: json['action_digest'] as String? ?? '',
      decision: json['decision'] as String? ?? 'deny',
      message: json['message'] as String?,
      acknowledgedTruncation: json['acknowledged_truncation'] as bool? ?? false,
      decisionTs: (json['decision_ts'] as num?)?.toInt() ?? 0,
    );
  }

  Map<String, dynamic> toJson() => {
    'request_id': requestId,
    'session_id': sessionId,
    'action_digest': actionDigest,
    'decision': decision,
    'message': message,
    'acknowledged_truncation': acknowledgedTruncation,
    'decision_ts': decisionTs,
  };
}

class ApprovalResolvedPayload {
  final String requestId;
  final String sessionId;
  final String status; // 'approved', 'denied', 'expired', 'cancelled', 'interrupted'
  final String? resolvedByDevice;
  final int resolvedAt;

  ApprovalResolvedPayload({
    required this.requestId,
    required this.sessionId,
    required this.status,
    this.resolvedByDevice,
    required this.resolvedAt,
  });

  factory ApprovalResolvedPayload.fromJson(Map<String, dynamic> json) {
    return ApprovalResolvedPayload(
      requestId: json['request_id'] as String? ?? '',
      sessionId: json['session_id'] as String? ?? '',
      status: json['status'] as String? ?? 'unknown',
      resolvedByDevice: json['resolved_by_device'] as String?,
      resolvedAt: (json['resolved_at'] as num?)?.toInt() ?? 0,
    );
  }

  Map<String, dynamic> toJson() => {
    'request_id': requestId,
    'session_id': sessionId,
    'status': status,
    'resolved_by_device': resolvedByDevice,
    'resolved_at': resolvedAt,
  };
}
