import 'dart:convert';
import 'package:flutter/material.dart';
import '../protocol/models.dart';
import '../theme/theme.dart';
import '../theme/tokens.dart';

class CodePreview extends StatelessWidget {
  final dynamic preview;
  final bool isTruncated;
  final TruncationMetadata? truncation;
  final String toolName;

  const CodePreview({
    super.key,
    required this.preview,
    this.isTruncated = false,
    this.truncation,
    required this.toolName,
  });

  String _formatPreview() {
    if (preview == null) return '(empty action)';
    if (preview is String) return preview as String;
    if (preview is Map) {
      final map = preview as Map;
      if (map.containsKey('command')) {
        return '\$ ${map['command']}';
      }
      if (map.containsKey('preview') && map['preview'] is String) {
        final header = map['file_path'] is String ? '# ${map['file_path']}\n' : '';
        return '$header${map['preview']}';
      }
      const encoder = JsonEncoder.withIndent('  ');
      return encoder.convert(map);
    }
    return preview.toString();
  }

  @override
  Widget build(BuildContext context) {
    final palette = KadivoxPalette.of(context);
    final formattedText = _formatPreview();
    final isBashTruncated = isTruncated && toolName.toLowerCase() == 'bash';

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (isTruncated)
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
            margin: const EdgeInsets.only(bottom: 8),
            decoration: BoxDecoration(
              color: isBashTruncated ? palette.dangerSurface : palette.warningSurface,
              borderRadius: BorderRadius.circular(KadivoxTokens.radiusSmall),
              border: Border.all(
                color: isBashTruncated ? palette.dangerFg : palette.warningFg,
                width: 1,
              ),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(
                  isBashTruncated ? Icons.gpp_bad_outlined : Icons.warning_amber_rounded,
                  color: isBashTruncated ? palette.dangerFg : palette.warningFg,
                  size: 18,
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    isBashTruncated
                        ? 'Cannot safely approve this action remotely. Command exceeds safe preview limit (${truncation?.originalLines ?? 50}+ lines). Please inspect and approve on desktop.'
                        : 'Action truncated: ${truncation?.originalLines ?? 0} lines total (${truncation?.previewLines ?? 0} lines previewed).',
                    style: TextStyle(
                      color: isBashTruncated ? palette.dangerFg : palette.warningFg,
                      fontSize: 12,
                      fontWeight: FontWeight.w600,
                      height: 1.4,
                    ),
                  ),
                ),
              ],
            ),
          ),
        Container(
          padding: const EdgeInsets.all(KadivoxTokens.space12),
          decoration: BoxDecoration(
            color: palette.codeBackground,
            borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
            border: Border.all(color: palette.border, width: 1),
          ),
          child: SelectableText(
            formattedText,
            style: TextStyle(
              fontFamily: 'monospace',
              fontSize: 13,
              height: 1.45,
              color: palette.textPrimary,
            ),
          ),
        ),
      ],
    );
  }
}
