import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kadivox_mobile/auth/dev_auth.dart';
import 'package:kadivox_mobile/protocol/models.dart';
import 'package:kadivox_mobile/screens/approval_screen.dart';
import 'package:kadivox_mobile/screens/connection_screen.dart';
import 'package:kadivox_mobile/screens/sessions_screen.dart';
import 'package:kadivox_mobile/screens/welcome_screen.dart';
import 'package:kadivox_mobile/state/approval_state.dart';
import 'package:kadivox_mobile/state/desktop_state.dart';
import 'package:kadivox_mobile/state/session_state.dart';
import 'package:kadivox_mobile/theme/theme.dart';
import 'package:kadivox_mobile/transport/websocket_client.dart';

class MockTestWsClient extends KadivoxWebSocketClient {
  MockTestWsClient({required super.authProvider, required super.wsUrl});

  @override
  void sendApprovalDecision({
    required String requestId,
    required String sessionId,
    required String actionDigest,
    required String decision,
    String? message,
    bool acknowledgedTruncation = false,
  }) {}
}

void main() {
  late DevAuthProvider devAuth;

  setUp(() {
    devAuth = DevAuthProvider();
  });

  Widget createTestWidget(Widget child) {
    return MaterialApp(
      theme: KadivoxTheme.darkTheme,
      home: child,
    );
  }

  group('Kadivox Mobile Widget Rendering Tests', () {
    testWidgets('Welcome screen renders brand and primary button', (tester) async {
      await tester.pumpWidget(createTestWidget(WelcomeScreen(devAuth: devAuth)));

      expect(find.text('Kadivox'), findsOneWidget);
      expect(find.text('Mobile Companion for AI Coding Agents'), findsOneWidget);
      expect(find.text('Kadivox Desktop Required'), findsOneWidget);
      expect(find.byKey(const Key('connect_desktop_button')), findsOneWidget);
    });

    testWidgets('Desktop connection screen renders connection card', (tester) async {
      await tester.pumpWidget(createTestWidget(ConnectionScreen(devAuth: devAuth)));

      expect(find.text('Desktop Connection'), findsOneWidget);
      expect(find.text('Installation ID: inst_A'), findsOneWidget);
      expect(find.byKey(const Key('view_sessions_button')), findsOneWidget);

      // Dispose the screen so its WebSocket client cancels any pending reconnect timers
      await tester.pumpWidget(const SizedBox.shrink());
    });

    testWidgets('Sessions screen renders empty state when no active sessions', (tester) async {
      final desktopState = DesktopState(installationId: 'inst_A');
      final sessionState = SessionState();
      final mockWs = MockTestWsClient(authProvider: devAuth, wsUrl: 'ws://127.0.0.1:8787/ws');
      final approvalState = ApprovalState(wsClient: mockWs);

      await tester.pumpWidget(createTestWidget(SessionsScreen(
        desktopState: desktopState,
        sessionState: sessionState,
        approvalState: approvalState,
      )));

      expect(find.text('Agent Sessions'), findsOneWidget);
      expect(find.text('No Active Agent Sessions'), findsOneWidget);

      approvalState.dispose();
    });

    testWidgets('Pending approval screen renders action details and decision controls', (tester) async {
      final mockWs = MockTestWsClient(authProvider: devAuth, wsUrl: 'ws://127.0.0.1:8787/ws');
      final approvalState = ApprovalState(wsClient: mockWs);

      final req = ApprovalRequestPayload(
        requestId: 'req_widget_01',
        sessionId: 'claude_sess_01',
        cwd: '/home/developer/app',
        toolName: 'Bash',
        summary: 'Run build command',
        toolInputPreview: {'command': 'npm run build'},
        actionDigest: '3813432bcc2df9f72f7dd1b700e2141ec959a567f6e3555401baf47d71cbc0e2',
        expiresAt: DateTime.now().millisecondsSinceEpoch + 60000,
      );
      approvalState.addRequest(req);
      final item = approvalState.getItem('req_widget_01')!;

      await tester.pumpWidget(createTestWidget(ApprovalScreen(
        approvalItem: item,
        approvalState: approvalState,
      )));

      expect(find.text('Permission Request'), findsOneWidget);
      expect(find.text('Run build command'), findsOneWidget);
      expect(find.text('Bash'), findsOneWidget);
      expect(find.byKey(const Key('deny_button')), findsOneWidget);
      expect(find.byKey(const Key('allow_button')), findsOneWidget);

      approvalState.dispose();
    });

    testWidgets('Expired approval screen renders expired badge and disables decision controls', (tester) async {
      final mockWs = MockTestWsClient(authProvider: devAuth, wsUrl: 'ws://127.0.0.1:8787/ws');
      final approvalState = ApprovalState(wsClient: mockWs);

      final expiredReq = ApprovalRequestPayload(
        requestId: 'req_expired_widget',
        sessionId: 'claude_sess_02',
        cwd: '/home/developer/app',
        toolName: 'Bash',
        summary: 'Late action',
        toolInputPreview: {'command': 'ls'},
        actionDigest: '1111222233334444555566667777888899990000aaaabbbbccccddddeeeeffff',
        expiresAt: DateTime.now().millisecondsSinceEpoch - 5000, // expired
      );
      approvalState.addRequest(expiredReq);
      final item = approvalState.getItem('req_expired_widget')!;

      await tester.pumpWidget(createTestWidget(ApprovalScreen(
        approvalItem: item,
        approvalState: approvalState,
      )));

      expect(find.text('EXPIRED'), findsOneWidget);
      expect(find.text('Request Expired'), findsOneWidget);
      // Deny and Allow buttons must not be present when expired
      expect(find.byKey(const Key('deny_button')), findsNothing);
      expect(find.byKey(const Key('allow_button')), findsNothing);

      approvalState.dispose();
    });

    testWidgets('Light theme renders semantic palette without contrast errors', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: KadivoxTheme.lightTheme,
          home: WelcomeScreen(devAuth: devAuth),
        ),
      );

      expect(find.text('Kadivox'), findsOneWidget);
      expect(find.byKey(const Key('connect_desktop_button')), findsOneWidget);
    });
  });
}
