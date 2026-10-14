import 'package:flutter/material.dart';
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
    if (isExpired || remainingSeconds <= 0) {
      return Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        decoration: BoxDecoration(
          color: KadivoxTokens.dangerBg,
          borderRadius: BorderRadius.circular(KadivoxTokens.radiusPill),
          border: Border.all(color: KadivoxTokens.dangerRed.withAlpha(128)),
        ),
        child: const Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.timer_off_outlined, size: 14, color: KadivoxTokens.dangerRed),
            SizedBox(width: 4),
            Text(
              'EXPIRED',
              style: TextStyle(
                color: KadivoxTokens.dangerRed,
                fontSize: 12,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
      );
    }

    Color color = KadivoxTokens.primaryBlue;
    Color bg = KadivoxTokens.primaryBlue.withAlpha(38);

    if (remainingSeconds <= 15) {
      color = KadivoxTokens.dangerRed;
      bg = KadivoxTokens.dangerBg;
    } else if (remainingSeconds <= 30) {
      color = KadivoxTokens.warningAmber;
      bg = KadivoxTokens.warningBg;
    }

    final minutes = remainingSeconds ~/ 60;
    final seconds = remainingSeconds % 60;
    final formatted = '${minutes.toString().padLeft(2, '0')}:${seconds.toString().padLeft(2, '0')}';

    return Container(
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
            ),
          ),
        ],
      ),
    );
  }
}
