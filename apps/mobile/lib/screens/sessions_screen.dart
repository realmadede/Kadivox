import 'package:flutter/material.dart';
import '../state/approval_state.dart';
import '../state/desktop_state.dart';
import '../state/session_state.dart';
import '../theme/tokens.dart';
import '../widgets/status_badge.dart';
import 'approval_screen.dart';

class SessionsScreen extends StatelessWidget {
  final DesktopState desktopState;
  final SessionState sessionState;
  final ApprovalState approvalState;

  const SessionsScreen({
    super.key,
    required this.desktopState,
    required this.sessionState,
    required this.approvalState,
  });

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge([sessionState, approvalState]),
      builder: (context, _) {
        final sessions = sessionState.sessions;
        final pendingApprovals = approvalState.pendingItems;

        return Scaffold(
          appBar: AppBar(
            title: const Text('Agent Sessions'),
            actions: [
              if (pendingApprovals.isNotEmpty)
                Padding(
                  padding: const EdgeInsets.only(right: 16),
                  child: Center(
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                      decoration: BoxDecoration(
                        color: KadivoxTokens.dangerBg,
                        borderRadius: BorderRadius.circular(KadivoxTokens.radiusPill),
                        border: Border.all(color: KadivoxTokens.dangerRed),
                      ),
                      child: Text(
                        '${pendingApprovals.length} Pending',
                        style: const TextStyle(
                          color: KadivoxTokens.dangerRed,
                          fontWeight: FontWeight.bold,
                          fontSize: 12,
                        ),
                      ),
                    ),
                  ),
                ),
            ],
          ),
          body: SafeArea(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                // Top Pending Approval Banner if any approvals pending
                if (pendingApprovals.isNotEmpty)
                  GestureDetector(
                    key: const Key('pending_approvals_banner'),
                    onTap: () {
                      final first = pendingApprovals.first;
                      Navigator.of(context).push(
                        MaterialPageRoute(
                          builder: (context) => ApprovalScreen(
                            approvalItem: first,
                            approvalState: approvalState,
                          ),
                        ),
                      );
                    },
                    child: Container(
                      margin: const EdgeInsets.all(KadivoxTokens.space16),
                      padding: const EdgeInsets.all(KadivoxTokens.space16),
                      decoration: BoxDecoration(
                        color: KadivoxTokens.primaryBlue.withAlpha(31),
                        borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
                        border: Border.all(color: KadivoxTokens.primaryBlue.withAlpha(128)),
                      ),
                      child: Row(
                        children: [
                          const Icon(Icons.touch_app_outlined, color: KadivoxTokens.primaryBlue),
                          const SizedBox(width: 12),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  'Action Approval Requested',
                                  style: Theme.of(context).textTheme.titleLarge?.copyWith(
                                        fontSize: 15,
                                        color: KadivoxTokens.primaryBlue,
                                      ),
                                ),
                                const SizedBox(height: 2),
                                Text(
                                  '${pendingApprovals.length} permission prompt waiting for decision',
                                  style: Theme.of(context).textTheme.bodyMedium?.copyWith(fontSize: 12),
                                ),
                              ],
                            ),
                          ),
                          const Icon(Icons.chevron_right, color: KadivoxTokens.primaryBlue),
                        ],
                      ),
                    ),
                  ),

                Expanded(
                  child: sessions.isEmpty
                      ? _buildEmptyState(context)
                      : ListView.separated(
                          padding: const EdgeInsets.all(KadivoxTokens.space16),
                          itemCount: sessions.length,
                          separatorBuilder: (_, __) => const SizedBox(height: KadivoxTokens.space12),
                          itemBuilder: (context, index) {
                            final session = sessions[index];
                            final pendingForSession = pendingApprovals
                                .where((item) => item.request.sessionId == session.sessionId)
                                .toList();

                            return Card(
                              child: ListTile(
                                leading: Container(
                                  padding: const EdgeInsets.all(8),
                                  decoration: BoxDecoration(
                                    color: KadivoxTokens.darkBg,
                                    borderRadius: BorderRadius.circular(KadivoxTokens.radiusSmall),
                                  ),
                                  child: const Icon(Icons.terminal, color: KadivoxTokens.primaryBlue),
                                ),
                                title: Text(
                                  session.agentType,
                                  style: const TextStyle(fontWeight: FontWeight.w700),
                                ),
                                subtitle: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    const SizedBox(height: 4),
                                    Text(
                                      'Session: ${session.sessionId}',
                                      style: Theme.of(context).textTheme.labelSmall,
                                    ),
                                    Text(
                                      'Dir: ${session.cwd}',
                                      style: Theme.of(context).textTheme.labelSmall,
                                      maxLines: 1,
                                      overflow: TextOverflow.ellipsis,
                                    ),
                                  ],
                                ),
                                trailing: pendingForSession.isNotEmpty
                                    ? const StatusBadge(label: 'Prompting', variant: BadgeVariant.warning)
                                    : const StatusBadge(label: 'Active', variant: BadgeVariant.online),
                                onTap: () {
                                  if (pendingForSession.isNotEmpty) {
                                    Navigator.of(context).push(
                                      MaterialPageRoute(
                                        builder: (context) => ApprovalScreen(
                                          approvalItem: pendingForSession.first,
                                          approvalState: approvalState,
                                        ),
                                      ),
                                    );
                                  }
                                },
                              ),
                            );
                          },
                        ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }

  Widget _buildEmptyState(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(KadivoxTokens.space32),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            const Icon(
              Icons.hourglass_empty_rounded,
              size: 48,
              color: KadivoxTokens.darkTextTertiary,
            ),
            const SizedBox(height: KadivoxTokens.space16),
            Text(
              'No Active Agent Sessions',
              style: Theme.of(context).textTheme.titleLarge?.copyWith(
                    color: KadivoxTokens.darkTextSecondary,
                  ),
            ),
            const SizedBox(height: KadivoxTokens.space8),
            Text(
              'Launch Claude Code in your project directory on the desktop. Kadivox will detect new sessions automatically.',
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                    color: KadivoxTokens.darkTextTertiary,
                    fontSize: 13,
                  ),
            ),
          ],
        ),
      ),
    );
  }
}
