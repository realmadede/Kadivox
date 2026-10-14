import 'package:flutter/material.dart';
import '../state/approval_state.dart';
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

  void _onDeny() async {
    try {
      await widget.approvalState.submitDecision(
        requestId: widget.approvalItem.request.requestId,
        decision: 'deny',
        message: 'Denied by user on Kadivox mobile companion.',
      );
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Submission failed: $e'), backgroundColor: KadivoxTokens.dangerBg),
        );
      }
    }
  }

  void _onAllow() async {
    if (!_confirmingAllow) {
      // Require deliberate interaction (two-step confirmation to prevent accidental taps)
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
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Submission failed: $e'), backgroundColor: KadivoxTokens.dangerBg),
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

  @override
  Widget build(BuildContext context) {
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
                  // Status Header Card
                  _buildStatusHeader(item),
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
                                  color: KadivoxTokens.primaryBlue.withAlpha(38),
                                  borderRadius: BorderRadius.circular(KadivoxTokens.radiusSmall),
                                ),
                                child: Text(
                                  req.toolName,
                                  style: const TextStyle(
                                    color: KadivoxTokens.primaryBlue,
                                    fontWeight: FontWeight.bold,
                                    fontSize: 13,
                                  ),
                                ),
                              ),
                              const Spacer(),
                              Text(
                                'Session: ${req.sessionId.length > 12 ? "${req.sessionId.substring(0, 12)}..." : req.sessionId}',
                                style: Theme.of(context).textTheme.labelSmall,
                              ),
                            ],
                          ),
                          const SizedBox(height: KadivoxTokens.space12),
                          Text(
                            req.summary,
                            style: Theme.of(context).textTheme.titleLarge?.copyWith(fontSize: 16),
                          ),
                          const SizedBox(height: 8),
                          Row(
                            children: [
                              const Icon(Icons.folder_outlined, size: 14, color: KadivoxTokens.darkTextTertiary),
                              const SizedBox(width: 4),
                              Expanded(
                                child: Text(
                                  req.cwd,
                                  style: Theme.of(context).textTheme.labelSmall,
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 4),
                          Row(
                            children: [
                              const Icon(Icons.fingerprint, size: 14, color: KadivoxTokens.darkTextTertiary),
                              const SizedBox(width: 4),
                              Expanded(
                                child: Text(
                                  'Digest: ${req.actionDigest.substring(0, 16)}...',
                                  style: Theme.of(context).textTheme.labelSmall?.copyWith(fontFamily: 'monospace'),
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
                    style: Theme.of(context).textTheme.titleLarge?.copyWith(fontSize: 14),
                  ),
                  const SizedBox(height: KadivoxTokens.space8),
                  CodePreview(
                    preview: req.toolInputPreview,
                    isTruncated: req.isTruncated,
                    truncation: req.truncation,
                    toolName: req.toolName,
                  ),
                  const SizedBox(height: KadivoxTokens.space24),

                  // Action Buttons Section
                  if (canDecide) ...[
                    if (!canSafelyAllow)
                      Container(
                        padding: const EdgeInsets.all(KadivoxTokens.space12),
                        margin: const EdgeInsets.only(bottom: KadivoxTokens.space16),
                        decoration: BoxDecoration(
                          color: KadivoxTokens.dangerBg,
                          borderRadius: BorderRadius.circular(KadivoxTokens.radiusSmall),
                          border: Border.all(color: KadivoxTokens.dangerRed),
                        ),
                        child: const Row(
                          children: [
                            Icon(Icons.shield_outlined, color: KadivoxTokens.dangerRed, size: 18),
                            SizedBox(width: 8),
                            Expanded(
                              child: Text(
                                'Remote Allow is disabled because this shell action was truncated. You may Deny remotely or inspect and approve on desktop.',
                                style: TextStyle(color: KadivoxTokens.dangerRed, fontSize: 12),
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
                              backgroundColor: KadivoxTokens.dangerBg,
                              foregroundColor: KadivoxTokens.dangerRed,
                              side: const BorderSide(color: KadivoxTokens.dangerRed, width: 1.5),
                            ),
                            onPressed: _onDeny,
                            child: const Text('Deny Action'),
                          ),
                        ),
                        const SizedBox(width: KadivoxTokens.space12),

                        // Allow Button (with deliberate 2-step confirmation)
                        Expanded(
                          child: ElevatedButton(
                            key: const Key('allow_button'),
                            style: ElevatedButton.styleFrom(
                              backgroundColor: canSafelyAllow
                                  ? (_confirmingAllow ? KadivoxTokens.warningAmber : KadivoxTokens.primaryBlue)
                                  : KadivoxTokens.darkBorder,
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
                    // Non-decidable state banner (submitting, approved, denied, expired, etc.)
                    _buildResolutionBanner(item),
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
        return const StatusBadge(label: 'Outcome Unknown', variant: BadgeVariant.warning);
    }
  }

  Widget _buildResolutionBanner(ApprovalItem item) {
    if (item.status == ApprovalUiStatus.submitting) {
      return Container(
        padding: const EdgeInsets.all(KadivoxTokens.space16),
        decoration: BoxDecoration(
          color: KadivoxTokens.darkSurface,
          borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
          border: Border.all(color: KadivoxTokens.darkBorder),
        ),
        child: const Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            SizedBox(
              width: 18,
              height: 18,
              child: CircularProgressIndicator(strokeWidth: 2, color: KadivoxTokens.primaryBlue),
            ),
            SizedBox(width: 12),
            Text(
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
        color = KadivoxTokens.successGreen;
        icon = Icons.check_circle_outline;
        break;
      case ApprovalUiStatus.denied:
        title = 'Action Denied';
        subtitle = 'Claude Code was instructed to block tool execution.';
        color = KadivoxTokens.dangerRed;
        icon = Icons.block_outlined;
        break;
      case ApprovalUiStatus.expired:
        title = 'Request Expired';
        subtitle = 'Exceeded 90-second timeout. Request failed closed on desktop.';
        color = KadivoxTokens.warningAmber;
        icon = Icons.timer_off_outlined;
        break;
      case ApprovalUiStatus.cancelled:
        title = 'Request Cancelled';
        subtitle = 'Cancelled by agent or session termination.';
        color = KadivoxTokens.darkTextSecondary;
        icon = Icons.cancel_outlined;
        break;
      case ApprovalUiStatus.interrupted:
        title = 'Request Interrupted';
        subtitle = 'Desktop daemon disconnected mid-flight.';
        color = KadivoxTokens.dangerRed;
        icon = Icons.error_outline;
        break;
      default:
        title = 'Outcome Unknown';
        subtitle = 'Connection interrupted before resolution confirmation was received.';
        color = KadivoxTokens.warningAmber;
        icon = Icons.help_outline;
    }

    return Container(
      padding: const EdgeInsets.all(KadivoxTokens.space16),
      decoration: BoxDecoration(
        color: color.withAlpha(25),
        borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
        border: Border.all(color: color.withAlpha(76)),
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
                  style: TextStyle(color: color, fontWeight: FontWeight.bold, fontSize: 15),
                ),
                const SizedBox(height: 2),
                Text(
                  subtitle,
                  style: Theme.of(context).textTheme.bodyMedium?.copyWith(fontSize: 12),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
