import 'package:flutter/material.dart';
import '../state/approval_state.dart';
import '../state/desktop_state.dart';
import '../state/session_state.dart';
import '../theme/theme.dart';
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
    final palette = KadivoxPalette.of(context);
    final textTheme = Theme.of(context).textTheme;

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
                        color: palette.dangerSurface,
                        borderRadius: BorderRadius.circular(KadivoxTokens.radiusPill),
                        border: Border.all(color: palette.dangerFg),
                      ),
                      child: Text(
                        '${pendingApprovals.length} Pending',
                        style: TextStyle(
                          color: palette.dangerFg,
                          fontWeight: FontWeight.w700,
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
                // Top Pending Approval Banner when decisions are waiting
                if (pendingApprovals.isNotEmpty)
                  GestureDetector(
                    key: const Key('pending_approvals_banner'),
                    onTap: () {
                      final first = pendingApprovals.first;
                      Navigator.of(context).push(
                        MaterialPageRoute<void>(
                          builder: (context) => ApprovalScreen(
                            approvalItem: first,
                            approvalState: approvalState,
                          ),
                        ),
                      );
                    },
                    child: Container(
                      margin: const EdgeInsets.fromLTRB(
                        KadivoxTokens.space16,
                        KadivoxTokens.space12,
                        KadivoxTokens.space16,
                        0,
                      ),
                      padding: const EdgeInsets.all(KadivoxTokens.space16),
                      decoration: BoxDecoration(
                        color: palette.primary.withAlpha(24),
                        borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
                        border: Border.all(color: palette.primary.withAlpha(115)),
                      ),
                      child: Row(
                        children: [
                          Icon(Icons.shield_outlined, color: palette.primary, size: 20),
                          const SizedBox(width: 12),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  'Action Approval Requested',
                                  style: textTheme.titleLarge?.copyWith(
                                    fontSize: 15,
                                    color: palette.primary,
                                  ),
                                ),
                                const SizedBox(height: 2),
                                Text(
                                  pendingApprovals.length == 1
                                      ? '1 permission prompt waiting for review'
                                      : '${pendingApprovals.length} permission prompts waiting for review',
                                  style: textTheme.bodyMedium?.copyWith(fontSize: 12),
                                ),
                              ],
                            ),
                          ),
                          Icon(Icons.chevron_right, color: palette.primary),
                        ],
                      ),
                    ),
                  ),

                Expanded(
                  child: sessions.isEmpty
                      ? _buildEmptyState(context, palette, textTheme)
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
                              child: InkWell(
                                borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
                                onTap: pendingForSession.isNotEmpty
                                    ? () {
                                        Navigator.of(context).push(
                                          MaterialPageRoute<void>(
                                            builder: (context) => ApprovalScreen(
                                              approvalItem: pendingForSession.first,
                                              approvalState: approvalState,
                                            ),
                                          ),
                                        );
                                      }
                                    : null,
                                child: Padding(
                                  padding: const EdgeInsets.all(KadivoxTokens.space16),
                                  child: Row(
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: [
                                      Container(
                                        padding: const EdgeInsets.all(8),
                                        decoration: BoxDecoration(
                                          color: palette.surfaceElevated,
                                          borderRadius:
                                              BorderRadius.circular(KadivoxTokens.radiusSmall),
                                          border: Border.all(color: palette.border),
                                        ),
                                        child: Icon(
                                          Icons.terminal_rounded,
                                          size: 18,
                                          color: palette.primary,
                                        ),
                                      ),
                                      const SizedBox(width: KadivoxTokens.space12),
                                      Expanded(
                                        child: Column(
                                          crossAxisAlignment: CrossAxisAlignment.start,
                                          children: [
                                            Text(
                                              session.agentType,
                                              style: textTheme.titleLarge?.copyWith(fontSize: 15),
                                            ),
                                            const SizedBox(height: 4),
                                            Text(
                                              session.cwd,
                                              style: textTheme.labelSmall?.copyWith(
                                                fontFamily: 'monospace',
                                                color: palette.textSecondary,
                                              ),
                                              maxLines: 1,
                                              overflow: TextOverflow.ellipsis,
                                            ),
                                            const SizedBox(height: 2),
                                            Text(
                                              'Session: ${session.sessionId}',
                                              style: textTheme.labelSmall,
                                              maxLines: 1,
                                              overflow: TextOverflow.ellipsis,
                                            ),
                                          ],
                                        ),
                                      ),
                                      const SizedBox(width: 8),
                                      pendingForSession.isNotEmpty
                                          ? const StatusBadge(
                                              label: 'Prompting',
                                              variant: BadgeVariant.warning,
                                            )
                                          : const StatusBadge(
                                              label: 'Active',
                                              variant: BadgeVariant.online,
                                            ),
                                    ],
                                  ),
                                ),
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

  Widget _buildEmptyState(
    BuildContext context,
    KadivoxPalette palette,
    TextTheme textTheme,
  ) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(KadivoxTokens.space32),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(
              Icons.terminal_outlined,
              size: 40,
              color: palette.textTertiary,
            ),
            const SizedBox(height: KadivoxTokens.space16),
            Text(
              'No Active Agent Sessions',
              style: textTheme.titleLarge?.copyWith(
                color: palette.textSecondary,
              ),
            ),
            const SizedBox(height: KadivoxTokens.space8),
            Text(
              'Start a Claude Code session in any configured project directory on your workstation. Active sessions appear here automatically.',
              textAlign: TextAlign.center,
              style: textTheme.bodyMedium?.copyWith(
                color: palette.textTertiary,
                fontSize: 13,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
