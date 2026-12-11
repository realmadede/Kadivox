import 'package:flutter/material.dart';
import '../theme/theme.dart';
import '../theme/tokens.dart';

class CountdownTimerWidget extends StatelessWidget {
  final int remainingSeconds;
  final bool isExpired;

  const CountdownTimerWidget({
    super.key,
    required this.remainingSeconds,
    this.isExpired = false,
  });

  @override
  Widget build(BuildContext context) {
    final palette = KadivoxPalette.of(context);

    if (isExpired || remainingSeconds <= 0) {
      return Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        decoration: BoxDecoration(
          color: palette.dangerSurface,
          borderRadius: BorderRadius.circular(KadivoxTokens.radiusPill),
          border: Border.all(color: palette.dangerFg.withAlpha(128)),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.timer_off_outlined, size: 14, color: palette.dangerFg),
            const SizedBox(width: 4),
            Text(
              'EXPIRED',
              style: TextStyle(
                color: palette.dangerFg,
                fontSize: 12,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
      );
    }

    Color color = palette.primary;
    Color bg = palette.primary.withAlpha(32);

    if (remainingSeconds <= 15) {
      color = palette.dangerFg;
      bg = palette.dangerSurface;
    } else if (remainingSeconds <= 30) {
      color = palette.warningFg;
      bg = palette.warningSurface;
    }

    final minutes = remainingSeconds ~/ 60;
    final seconds = remainingSeconds % 60;
    final formatted =
        '${minutes.toString().padLeft(2, '0')}:${seconds.toString().padLeft(2, '0')}';

    return AnimatedContainer(
      duration: KadivoxMotion.duration(context, const Duration(milliseconds: 160)),
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(KadivoxTokens.radiusPill),
        border: Border.all(color: color.withAlpha(102)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Icons.timer_outlined, size: 14, color: color),
          const SizedBox(width: 4),
          Text(
            formatted,
            style: TextStyle(
              color: color,
              fontSize: 13,
              fontWeight: FontWeight.w700,
              fontFamily: 'monospace',
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
        ],
      ),
    );
  }
}
