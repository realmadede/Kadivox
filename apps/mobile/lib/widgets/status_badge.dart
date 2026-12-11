import 'package:flutter/material.dart';
import '../theme/theme.dart';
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
    final palette = KadivoxPalette.of(context);
    Color bg;
    Color text;
    IconData icon;

    switch (variant) {
      case BadgeVariant.online:
        bg = palette.successSurface.withAlpha(115);
        text = palette.successFg;
        icon = Icons.check_circle_outline;
        break;
      case BadgeVariant.offline:
        bg = palette.surfaceElevated;
        text = palette.textSecondary;
        icon = Icons.cloud_off_outlined;
        break;
      case BadgeVariant.pending:
        bg = palette.primary.withAlpha(32);
        text = palette.primary;
        icon = Icons.hourglass_top_outlined;
        break;
      case BadgeVariant.approved:
        bg = palette.successSurface.withAlpha(115);
        text = palette.successFg;
        icon = Icons.verified_outlined;
        break;
      case BadgeVariant.denied:
        bg = palette.dangerSurface.withAlpha(128);
        text = palette.dangerFg;
        icon = Icons.block_outlined;
        break;
      case BadgeVariant.warning:
        bg = palette.warningSurface.withAlpha(128);
        text = palette.warningFg;
        icon = Icons.warning_amber_outlined;
        break;
    }

    return AnimatedContainer(
      duration: KadivoxMotion.duration(context, const Duration(milliseconds: 180)),
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(KadivoxTokens.radiusPill),
        border: Border.all(color: text.withAlpha(84), width: 1),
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
              letterSpacing: 0.15,
            ),
          ),
        ],
      ),
    );
  }
}
