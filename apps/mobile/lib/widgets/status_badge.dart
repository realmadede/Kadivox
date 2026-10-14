import 'package:flutter/material.dart';
import '../theme/tokens.dart';

enum BadgeVariant {
  online,
  offline,
  pending,
  approved,
  denied,
  warning,
}

class StatusBadge extends StatelessWidget {
  final String label;
  final BadgeVariant variant;

  const StatusBadge({
    super.key,
    required this.label,
    required this.variant,
  });

  @override
  Widget build(BuildContext context) {
    Color bg;
    Color text;
    IconData icon;

    switch (variant) {
      case BadgeVariant.online:
        bg = KadivoxTokens.successBg.withAlpha(102);
        text = KadivoxTokens.successGreen;
        icon = Icons.check_circle_outline;
        break;
      case BadgeVariant.offline:
        bg = KadivoxTokens.darkBorder;
        text = KadivoxTokens.darkTextSecondary;
        icon = Icons.cloud_off_outlined;
        break;
      case BadgeVariant.pending:
        bg = KadivoxTokens.primaryBlue.withAlpha(38);
        text = KadivoxTokens.primaryBlue;
        icon = Icons.hourglass_top_outlined;
        break;
      case BadgeVariant.approved:
        bg = KadivoxTokens.successBg.withAlpha(102);
        text = KadivoxTokens.successGreen;
        icon = Icons.verified_outlined;
        break;
      case BadgeVariant.denied:
        bg = KadivoxTokens.dangerBg.withAlpha(102);
        text = KadivoxTokens.dangerRed;
        icon = Icons.block_outlined;
        break;
      case BadgeVariant.warning:
        bg = KadivoxTokens.warningBg.withAlpha(102);
        text = KadivoxTokens.warningAmber;
        icon = Icons.warning_amber_outlined;
        break;
    }

    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(KadivoxTokens.radiusPill),
        border: Border.all(color: text.withAlpha(76), width: 1),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: 14, color: text),
          const SizedBox(width: 5),
          Text(
            label,
            style: TextStyle(
              color: text,
              fontSize: 12,
              fontWeight: FontWeight.w600,
              letterSpacing: 0.2,
            ),
          ),
        ],
      ),
    );
  }
}
