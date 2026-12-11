import 'package:flutter_test/flutter_test.dart';
import 'package:kadivox_mobile/auth/dev_auth.dart';
import 'package:kadivox_mobile/protocol/models.dart';
import 'package:kadivox_mobile/state/approval_state.dart';
import 'package:kadivox_mobile/transport/websocket_client.dart';

// Test mock that records outgoing decisions without needing live socket
class MockWebSocketClient extends KadivoxWebSocketClient {
  final List<Map<String, dynamic>> sentDecisions = [];

  MockWebSocketClient({required super.authProvider, required super.wsUrl});

  @override
  void sendApprovalDecision({
    required String requestId,
    required String sessionId,
    required String actionDigest,
    required String decision,
    String? message,
    bool acknowledgedTruncation = false,
  }) {
    sentDecisions.add({
      'requestId': requestId,
      'sessionId': sessionId,
      'actionDigest': actionDigest,
      'decision': decision,
      'message': message,
      'acknowledgedTruncation': acknowledgedTruncation,
    });
  }
}

void main() {
  group('Approval State & Security Policy Tests', () {
    late DevAuthProvider auth;
    late MockWebSocketClient mockWs;
    late ApprovalState approvalState;

    setUp(() {
      auth = DevAuthProvider();
      mockWs = MockWebSocketClient(authProvider: auth, wsUrl: 'ws://127.0.0.1:8787/ws');
      approvalState = ApprovalState(wsClient: mockWs);
    });

    tearDown(() {
      approvalState.dispose();
    });

    test('registers pending approval request and verifies identifiers', () {
      final req = ApprovalRequestPayload(
        requestId: 'req_001',
        sessionId: 'claude_sess_abc',
        cwd: '/home/developer/kavodix',
        toolName: 'Bash',
        summary: 'Run flutter test',
        toolInputPreview: {'command': 'flutter test'},
        actionDigest: '3813432bcc2df9f72f7dd1b700e2141ec959a567f6e3555401baf47d71cbc0e2',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 90000,
      );

      approvalState.addRequest(req);

      expect(approvalState.pendingCount, equals(1));
      final item = approvalState.getItem('req_001');
      expect(item, isNotNull);
      expect(item!.request.sessionId, equals('claude_sess_abc'));
      expect(item.request.toolName, equals('Bash'));
      expect(item.status, equals(ApprovalUiStatus.pending));
    });

    test('allow action emits intended decision payload', () async {
      final req = ApprovalRequestPayload(
        requestId: 'req_allow_01',
        sessionId: 'claude_sess_01',
        cwd: '/home/dev/project',
        toolName: 'Bash',
        summary: 'Compile code',
        toolInputPreview: {'command': 'cargo check'},
        actionDigest: 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );
      approvalState.addRequest(req);

      await approvalState.submitDecision(
        requestId: 'req_allow_01',
        decision: 'allow',
      );

      expect(mockWs.sentDecisions.length, equals(1));
      final sent = mockWs.sentDecisions.first;
      expect(sent['requestId'], equals('req_allow_01'));
      expect(sent['decision'], equals('allow'));
      expect(sent['actionDigest'], equals('e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855'));

      final item = approvalState.getItem('req_allow_01');
      expect(item!.status, equals(ApprovalUiStatus.submitting));
    });

    test('deny action emits intended decision payload', () async {
      final req = ApprovalRequestPayload(
        requestId: 'req_deny_01',
        sessionId: 'claude_sess_02',
        cwd: '/home/dev/project',
        toolName: 'Bash',
        summary: 'Delete database',
        toolInputPreview: {'command': 'rm -rf /data'},
        actionDigest: 'abc00112233445566778899aabbccddeeff00112233445566778899aabbccdde',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );
      approvalState.addRequest(req);

      await approvalState.submitDecision(
        requestId: 'req_deny_01',
        decision: 'deny',
        message: 'Potentially destructive command blocked by user.',
      );

      expect(mockWs.sentDecisions.length, equals(1));
      final sent = mockWs.sentDecisions.first;
      expect(sent['decision'], equals('deny'));
      expect(sent['message'], equals('Potentially destructive command blocked by user.'));
    });

    test('expired request cannot be approved', () async {
      final req = ApprovalRequestPayload(
        requestId: 'req_expired_01',
        sessionId: 'claude_sess_03',
        cwd: '/home/dev/project',
        toolName: 'Bash',
        summary: 'Late command',
        toolInputPreview: {'command': 'echo late'},
        actionDigest: '1111222233334444555566667777888899990000aaaabbbbccccddddeeeeffff',
        expiresAt: DateTime.now().millisecondsSinceEpoch - 1000, // already expired!
      );
      approvalState.addRequest(req);

      final item = approvalState.getItem('req_expired_01')!;
      expect(item.isExpired, isTrue);
      expect(item.canDecide, isFalse);

      expect(
        () => approvalState.submitDecision(requestId: 'req_expired_01', decision: 'allow'),
        throwsA(isA<StateError>()),
      );
      expect(mockWs.sentDecisions, isEmpty);
    });

    test('duplicate taps do not submit multiple decisions', () async {
      final req = ApprovalRequestPayload(
        requestId: 'req_dup_01',
        sessionId: 'claude_sess_04',
        cwd: '/home/dev/project',
        toolName: 'Bash',
        summary: 'Double tap test',
        toolInputPreview: {'command': 'echo test'},
        actionDigest: '222233334444555566667777888899990000aaaabbbbccccddddeeeeffff1111',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );
      approvalState.addRequest(req);

      // First submit
      await approvalState.submitDecision(requestId: 'req_dup_01', decision: 'allow');
      expect(mockWs.sentDecisions.length, equals(1));

      // Attempt second submit while submitting
      expect(
        () => approvalState.submitDecision(requestId: 'req_dup_01', decision: 'allow'),
        throwsA(isA<StateError>()),
      );
      // No extra decision sent
      expect(mockWs.sentDecisions.length, equals(1));
    });

    test('missing/truncated context on Bash blocks unsafe remote approval', () async {
      final truncatedBashReq = ApprovalRequestPayload(
        requestId: 'req_trunc_01',
        sessionId: 'claude_sess_05',
        cwd: '/home/dev/project',
        toolName: 'Bash', // Dangerous tool!
        summary: 'Huge shell script',
        toolInputPreview: {'command': 'curl ... # 200 lines omitted'},
        isTruncated: true,
        truncation: TruncationMetadata(
          originalSizeBytes: 8192,
          previewSizeBytes: 1024,
          originalLines: 200,
          previewLines: 25,
        ),
        actionDigest: '33334444555566667777888899990000aaaabbbbccccddddeeeeffff11112222',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );
      approvalState.addRequest(truncatedBashReq);

      expect(truncatedBashReq.canSafelyApproveRemotely, isFalse);

      // Attempting to allow remotely must throw StateError
      expect(
        () => approvalState.submitDecision(requestId: 'req_trunc_01', decision: 'allow'),
        throwsA(isA<StateError>()),
      );

      // Denying remotely is permitted
      await approvalState.submitDecision(requestId: 'req_trunc_01', decision: 'deny');
      expect(mockWs.sentDecisions.length, equals(1));
      expect(mockWs.sentDecisions.first['decision'], equals('deny'));
    });

    test('resolution event updates the matching request and ignores unrelated requests', () {
      final req1 = ApprovalRequestPayload(
        requestId: 'req_res_01',
        sessionId: 'sess_1',
        cwd: '/path',
        toolName: 'Bash',
        summary: 'Action 1',
        toolInputPreview: 'cmd1',
        actionDigest: 'aaa',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );
      final req2 = ApprovalRequestPayload(
        requestId: 'req_res_02',
        sessionId: 'sess_1',
        cwd: '/path',
        toolName: 'Bash',
        summary: 'Action 2',
        toolInputPreview: 'cmd2',
        actionDigest: 'bbb',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );

      approvalState.addRequest(req1);
      approvalState.addRequest(req2);

      // Send resolution for req_res_01 only
      approvalState.handleApprovalResolved(ApprovalResolvedPayload(
        requestId: 'req_res_01',
        sessionId: 'sess_1',
        status: 'approved',
        resolvedByDevice: 'dev_mobile_A1',
        resolvedAt: 1776123470000,
      ));

      expect(approvalState.getItem('req_res_01')!.status, equals(ApprovalUiStatus.approved));
      // req_res_02 must remain pending!
      expect(approvalState.getItem('req_res_02')!.status, equals(ApprovalUiStatus.pending));

      // Send resolution for completely unknown ID
      approvalState.handleApprovalResolved(ApprovalResolvedPayload(
        requestId: 'req_unknown_xyz',
        sessionId: 'sess_1',
        status: 'denied',
        resolvedAt: 1776123470000,
      ));

      // req_res_02 is still pending
      expect(approvalState.getItem('req_res_02')!.status, equals(ApprovalUiStatus.pending));
    });

    test('transport disconnection transitions submitting approval to unknown uncertainty state (ADR-013)', () async {
      final req = ApprovalRequestPayload(
        requestId: 'req_uncertain_01',
        sessionId: 'claude_sess_09',
        cwd: '/home/dev/project',
        toolName: 'Bash',
        summary: 'Run migration',
        toolInputPreview: {'command': 'npm run migrate'},
        actionDigest: '4444555566667777888899990000aaaabbbbccccddddeeeeffff111122223333',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );
      approvalState.addRequest(req);

      await approvalState.submitDecision(
        requestId: 'req_uncertain_01',
        decision: 'allow',
      );
      expect(approvalState.getItem('req_uncertain_01')!.status, equals(ApprovalUiStatus.submitting));

      // Simulate socket drop before approval.resolved arrives
      mockWs.simulateDisconnectionForTest('Socket hangup');
      await Future<void>.delayed(Duration.zero);

      final item = approvalState.getItem('req_uncertain_01')!;
      expect(item.status, equals(ApprovalUiStatus.unknown));
      expect(item.isSubmitting, isFalse);
    });

    test('correlated error.response unlocks submitting item appropriately', () async {
      final req = ApprovalRequestPayload(
        requestId: 'req_err_corr_01',
        sessionId: 'claude_sess_10',
        cwd: '/home/dev/project',
        toolName: 'FileEdit',
        summary: 'Edit file',
        toolInputPreview: {'preview': 'truncated'},
        isTruncated: true,
        actionDigest: '555566667777888899990000aaaabbbbccccddddeeeeffff1111222233334444',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );
      approvalState.addRequest(req);

      await approvalState.submitDecision(
        requestId: 'req_err_corr_01',
        decision: 'allow',
      );
      expect(approvalState.getItem('req_err_corr_01')!.status, equals(ApprovalUiStatus.submitting));

      approvalState.handleErrorResponse(
        'ACTION_TRUNCATED_BLOCKED',
        'Blocked by desktop policy',
        'req_err_corr_01',
      );

      final item = approvalState.getItem('req_err_corr_01')!;
      expect(item.status, equals(ApprovalUiStatus.denied));
      expect(item.isSubmitting, isFalse);
    });
  });
}
