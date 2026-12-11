import 'package:flutter/material.dart';
import '../auth/dev_auth.dart';
import '../theme/theme.dart';
import '../theme/tokens.dart';
import 'connection_screen.dart';

class WelcomeScreen extends StatelessWidget {
  final DevAuthProvider devAuth;

  const WelcomeScreen({
    super.key,
    required this.devAuth,
  });

  @override
  Widget build(BuildContext context) {
    final palette = KadivoxPalette.of(context);
    final textTheme = Theme.of(context).textTheme;

    return Scaffold(
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: KadivoxTokens.space24),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const SizedBox(height: KadivoxTokens.space32),
              // Subtle top security posture eyebrow
              Align(
                alignment: Alignment.centerLeft,
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
                  decoration: BoxDecoration(
                    color: palette.surfaceElevated,
                    borderRadius: BorderRadius.circular(KadivoxTokens.radiusPill),
                    border: Border.all(color: palette.border),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Icon(Icons.verified_user_outlined, size: 13, color: palette.primary),
                      const SizedBox(width: 6),
                      Text(
                        'FAIL-CLOSED SUPERVISION',
                        style: TextStyle(
                          color: palette.textSecondary,
                          fontSize: 11,
                          fontWeight: FontWeight.w700,
                          letterSpacing: 0.7,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
              const Spacer(flex: 2),
              // Left-aligned editorial identity block (ADR-018 anti-slop layout pass)
              Row(
                children: [
                  Container(
                    width: 44,
                    height: 44,
                    decoration: BoxDecoration(
                      color: palette.surface,
                      borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
                      border: Border.all(color: palette.border),
                    ),
                    child: Icon(
                      Icons.terminal_rounded,
                      size: 22,
                      color: palette.primary,
                    ),
                  ),
                  const SizedBox(width: KadivoxTokens.space12),
                  Text(
                    'Kadivox',
                    style: textTheme.headlineMedium?.copyWith(
                      fontWeight: FontWeight.w800,
                      letterSpacing: -0.8,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: KadivoxTokens.space12),
              Text(
                'Mobile Companion for AI Coding Agents',
                style: textTheme.titleLarge?.copyWith(
                  color: palette.textPrimary,
                  fontWeight: FontWeight.w600,
                ),
              ),
              const SizedBox(height: KadivoxTokens.space8),
              Text(
                'Review sensitive tool actions, verify SHA-256 digests, and approve or block local coding sessions without exposing credentials or opening remote shells.',
                style: textTheme.bodyMedium?.copyWith(
                  color: palette.textSecondary,
                ),
              ),
              const SizedBox(height: KadivoxTokens.space24),
              // Workstation prerequisite callout
              Container(
                padding: const EdgeInsets.all(KadivoxTokens.space16),
                decoration: BoxDecoration(
                  color: palette.surface,
                  borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
                  border: Border.all(color: palette.border),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Icon(Icons.computer_outlined, size: 17, color: palette.primary),
                        const SizedBox(width: 8),
                        Text(
                          'Kadivox Desktop Required',
                          style: textTheme.titleLarge?.copyWith(fontSize: 14),
                        ),
                      ],
                    ),
                    const SizedBox(height: 6),
                    Text(
                      'Start Kadivox Desktop on your workstation to supervise Claude Code lifecycle hooks and forward bounded permission prompts to this device.',
                      style: textTheme.bodyMedium?.copyWith(fontSize: 13),
                    ),
                  ],
                ),
              ),
              const Spacer(flex: 3),
              // Primary Action
              ElevatedButton(
                key: const Key('connect_desktop_button'),
                style: ElevatedButton.styleFrom(
                  backgroundColor: palette.primary,
                  foregroundColor: Colors.white,
                ),
                onPressed: () {
                  Navigator.of(context).push(
                    MaterialPageRoute<void>(
                      builder: (context) => ConnectionScreen(devAuth: devAuth),
                    ),
                  );
                },
                child: const Text('Connect to Desktop'),
              ),
              const SizedBox(height: KadivoxTokens.space12),
              Center(
                child: Text(
                  'Zero AI provider keys requested • Outbound TLS relay',
                  style: textTheme.labelSmall?.copyWith(fontSize: 11),
                ),
              ),
              const SizedBox(height: KadivoxTokens.space16),
            ],
          ),
        ),
      ),
    );
  }
}
