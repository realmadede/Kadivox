import 'package:flutter/material.dart';
import '../state/approval_state.dart';
import '../theme/theme.dart';
import '../theme/tokens.dart';
import '../widgets/code_preview.dart';
import '../widgets/countdown_timer.dart';
import '../widgets/status_badge.dart';

class ApprovalScreen extends StatefulWidget {
  final ApprovalItem approvalItem;
  final ApprovalState approvalState;

  const ApprovalScreen({
    super.key,
    required this.approvalItem,
    required this.approvalState,
  });

  @override
  State<ApprovalScreen> createState() => _ApprovalScreenState();
}

class _ApprovalScreenState extends State<ApprovalScreen> {
  bool _confirmingAllow = false;

  Future<void> _onDeny() async {
    try {
      await widget.approvalState.submitDecision(
        requestId: widget.approvalItem.request.requestId,
        decision: 'deny',
        message: 'Denied by user on Kadivox mobile companion.',
      );
    } catch (e) {
      if (mounted) {
        final palette = KadivoxPalette.of(context);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Submission failed: $e'),
            backgroundColor: palette.dangerSurface,
          ),
        );
      }
    }
  }

  Future<void> _onAllow() async {
    if (!_confirmingAllow) {
      // Require deliberate two-step confirmation to prevent accidental taps
      setState(() {
        _confirmingAllow = true;
      });
      return;
    }

    try {
      await widget.approvalState.submitDecision(
        requestId: widget.approvalItem.request.requestId,
        decision: 'allow',
      );
    } catch (e) {
      if (mounted) {
        final palette = KadivoxPalette.of(context);
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Submission failed: $e'),
            backgroundColor: palette.dangerSurface,
          ),
        );
      }
    } finally {
      if (mounted) {
        setState(() {
          _confirmingAllow = false;
        });
      }
    }
  }

  String _shortDigest(String digest) {
    if (digest.length <= 16) return digest;
    return '${digest.substring(0, 16)}...';
  }

  @override
  Widget build(BuildContext context) {
    final palette = KadivoxPalette.of(context);
    final textTheme = Theme.of(context).textTheme;

    return ListenableBuilder(
      listenable: widget.approvalState,
      builder: (context, _) {
        final item = widget.approvalState.getItem(widget.approvalItem.request.requestId) ??
            widget.approvalItem;
        final req = item.request;
        final canDecide = item.canDecide;
        final canSafelyAllow = req.canSafelyApproveRemotely;

        return Scaffold(
          appBar: AppBar(
            title: const Text('Permission Request'),
            actions: [
              Padding(
                padding: const EdgeInsets.only(right: 16),
                child: Center(
                  child: CountdownTimerWidget(
                    remainingSeconds: item.remainingSeconds,
                    isExpired: item.isExpired,
                  ),
                ),
              ),
            ],
          ),
          body: SafeArea(
            child: SingleChildScrollView(
              padding: const EdgeInsets.all(KadivoxTokens.space16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Align(
                    alignment: Alignment.centerLeft,
                    child: _buildStatusHeader(item),
                  ),
                  const SizedBox(height: KadivoxTokens.space16),

                  // Action Context Card
                  Card(
                    child: Padding(
                      padding: const EdgeInsets.all(KadivoxTokens.space16),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            children: [
                              Container(
                                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                                decoration: BoxDecoration(
                                  color: palette.primary.withAlpha(32),
                                  borderRadius: BorderRadius.circular(KadivoxTokens.radiusSmall),
                                ),
                                child: Text(
                                  req.toolName,
                                  style: TextStyle(
                                    color: palette.primary,
                                    fontWeight: FontWeight.w700,
                                    fontSize: 13,
                                  ),
                                ),
                              ),
                              const Spacer(),
                              Text(
                                'Session: ${req.sessionId.length > 12 ? "${req.sessionId.substring(0, 12)}..." : req.sessionId}',
                                style: textTheme.labelSmall?.copyWith(fontFamily: 'monospace'),
                              ),
                            ],
                          ),
                          const SizedBox(height: KadivoxTokens.space12),
                          Text(
                            req.summary,
                            style: textTheme.titleLarge?.copyWith(fontSize: 16),
                          ),
                          const SizedBox(height: 10),
                          Row(
                            children: [
                              Icon(Icons.folder_outlined, size: 14, color: palette.textTertiary),
                              const SizedBox(width: 6),
                              Expanded(
                                child: Text(
                                  req.cwd,
                                  style: textTheme.labelSmall?.copyWith(fontFamily: 'monospace'),
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 4),
                          Row(
                            children: [
                              Icon(Icons.fingerprint, size: 14, color: palette.textTertiary),
                              const SizedBox(width: 6),
                              Expanded(
                                child: Text(
                                  'SHA-256: ${_shortDigest(req.actionDigest)}',
                                  style: textTheme.labelSmall?.copyWith(fontFamily: 'monospace'),
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                            ],
                          ),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(height: KadivoxTokens.space16),

                  // Code / Input Preview
                  Text(
                    'Action Details',
                    style: textTheme.titleLarge?.copyWith(fontSize: 14),
                  ),
                  const SizedBox(height: KadivoxTokens.space8),
                  CodePreview(
                    preview: req.toolInputPreview,
                    isTruncated: req.isTruncated,
                    truncation: req.truncation,
                    toolName: req.toolName,
                  ),
                  const SizedBox(height: KadivoxTokens.space24),

                  // High-contrast Decision Controls (Security-first clarity)
                  if (canDecide) ...[
                    if (!canSafelyAllow)
                      Container(
                        padding: const EdgeInsets.all(KadivoxTokens.space12),
                        margin: const EdgeInsets.only(bottom: KadivoxTokens.space16),
                        decoration: BoxDecoration(
                          color: palette.dangerSurface,
                          borderRadius: BorderRadius.circular(KadivoxTokens.radiusSmall),
                          border: Border.all(color: palette.dangerFg),
                        ),
                        child: Row(
                          children: [
                            Icon(Icons.shield_outlined, color: palette.dangerFg, size: 18),
                            const SizedBox(width: 8),
                            Expanded(
                              child: Text(
                                'Remote Allow is disabled because this shell action was truncated. You may Deny remotely or inspect and approve on desktop.',
                                style: TextStyle(
                                  color: palette.dangerFg,
                                  fontSize: 12,
                                  fontWeight: FontWeight.w600,
                                ),
                              ),
                            ),
                          ],
                        ),
                      ),
                    Row(
                      children: [
                        // Deny Button
                        Expanded(
                          child: ElevatedButton(
                            key: const Key('deny_button'),
                            style: ElevatedButton.styleFrom(
                              backgroundColor: palette.dangerSurface,
                              foregroundColor: palette.dangerFg,
                              side: BorderSide(color: palette.dangerFg, width: 1.5),
                            ),
                            onPressed: _onDeny,
                            child: const Text('Deny Action'),
                          ),
                        ),
                        const SizedBox(width: KadivoxTokens.space12),

                        // Allow Button (two-step deliberate confirmation)
                        Expanded(
                          child: ElevatedButton(
                            key: const Key('allow_button'),
                            style: ElevatedButton.styleFrom(
                              backgroundColor: canSafelyAllow
                                  ? (_confirmingAllow ? palette.warningFg : palette.primary)
                                  : palette.border,
                              foregroundColor: Colors.white,
                            ),
                            onPressed: canSafelyAllow ? _onAllow : null,
                            child: Text(
                              _confirmingAllow ? 'Confirm Allow?' : 'Allow Action',
                            ),
                          ),
                        ),
                      ],
                    ),
                  ] else ...[
                    _buildResolutionBanner(item, palette, textTheme),
                  ],
                ],
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _buildStatusHeader(ApprovalItem item) {
    switch (item.effectiveStatus) {
      case ApprovalUiStatus.pending:
        return const StatusBadge(label: 'Pending Decision', variant: BadgeVariant.pending);
      case ApprovalUiStatus.submitting:
        return const StatusBadge(label: 'Submitting Decision...', variant: BadgeVariant.pending);
      case ApprovalUiStatus.approved:
        return const StatusBadge(label: 'Approved', variant: BadgeVariant.approved);
      case ApprovalUiStatus.denied:
        return const StatusBadge(label: 'Denied', variant: BadgeVariant.denied);
      case ApprovalUiStatus.expired:
        return const StatusBadge(label: 'Expired', variant: BadgeVariant.warning);
      case ApprovalUiStatus.cancelled:
        return const StatusBadge(label: 'Cancelled', variant: BadgeVariant.offline);
      case ApprovalUiStatus.interrupted:
        return const StatusBadge(label: 'Interrupted', variant: BadgeVariant.offline);
      case ApprovalUiStatus.unknown:
        return const StatusBadge(
          label: 'Connection Lost • Result Uncertain',
          variant: BadgeVariant.warning,
        );
    }
  }

  Widget _buildResolutionBanner(
    ApprovalItem item,
    KadivoxPalette palette,
    TextTheme textTheme,
  ) {
    if (item.status == ApprovalUiStatus.submitting) {
      return Container(
        padding: const EdgeInsets.all(KadivoxTokens.space16),
        decoration: BoxDecoration(
          color: palette.surface,
          borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
          border: Border.all(color: palette.border),
        ),
        child: Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            SizedBox(
              width: 18,
              height: 18,
              child: CircularProgressIndicator(strokeWidth: 2, color: palette.primary),
            ),
            const SizedBox(width: 12),
            const Text(
              'Awaiting protocol resolution from desktop...',
              style: TextStyle(fontWeight: FontWeight.w600),
            ),
          ],
        ),
      );
    }

    String title;
    String subtitle;
    Color color;
    IconData icon;

    switch (item.effectiveStatus) {
      case ApprovalUiStatus.approved:
        title = 'Action Approved';
        subtitle = 'Delivered to Claude Code session on desktop.';
        color = palette.successFg;
        icon = Icons.check_circle_outline;
        break;
      case ApprovalUiStatus.denied:
        title = 'Action Denied';
        subtitle = 'Claude Code was instructed to block tool execution.';
        color = palette.dangerFg;
        icon = Icons.block_outlined;
        break;
      case ApprovalUiStatus.expired:
        title = 'Request Expired';
        subtitle = 'Exceeded 90-second timeout. Request failed closed on desktop.';
        color = palette.warningFg;
        icon = Icons.timer_off_outlined;
        break;
      case ApprovalUiStatus.cancelled:
        title = 'Request Cancelled';
        subtitle = 'Cancelled by agent or session termination.';
        color = palette.textSecondary;
        icon = Icons.cancel_outlined;
        break;
      case ApprovalUiStatus.interrupted:
        title = 'Request Interrupted';
        subtitle = 'Desktop daemon disconnected mid-flight.';
        color = palette.dangerFg;
        icon = Icons.error_outline;
        break;
      default:
        title = 'Connection Lost / Result Uncertain';
        subtitle =
            'Connection dropped before confirmation arrived. Check your workstation terminal.';
        color = palette.warningFg;
        icon = Icons.help_outline;
    }

    return Container(
      padding: const EdgeInsets.all(KadivoxTokens.space16),
      decoration: BoxDecoration(
        color: color.withAlpha(25),
        borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
        border: Border.all(color: color.withAlpha(84)),
      ),
      child: Row(
        children: [
          Icon(icon, color: color, size: 24),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  title,
                  style: TextStyle(color: color, fontWeight: FontWeight.w700, fontSize: 15),
                ),
                const SizedBox(height: 2),
                Text(
                  subtitle,
                  style: textTheme.bodyMedium?.copyWith(fontSize: 12),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
