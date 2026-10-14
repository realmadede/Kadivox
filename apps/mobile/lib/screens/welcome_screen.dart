import 'package:flutter/material.dart';
import '../auth/dev_auth.dart';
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
    return Scaffold(
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: KadivoxTokens.space24),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const Spacer(flex: 2),
              // Brand Icon
              Center(
                child: Container(
                  width: 80,
                  height: 80,
                  decoration: BoxDecoration(
                    color: KadivoxTokens.primaryBlue.withAlpha(31),
                    borderRadius: BorderRadius.circular(KadivoxTokens.radiusLarge),
                    border: Border.all(color: KadivoxTokens.primaryBlue.withAlpha(76), width: 1.5),
                  ),
                  child: const Icon(
                    Icons.terminal_rounded,
                    size: 40,
                    color: KadivoxTokens.primaryBlue,
                  ),
                ),
              ),
              const SizedBox(height: KadivoxTokens.space24),
              // App Identity
              Text(
                'Kadivox',
                textAlign: TextAlign.center,
                style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                      fontWeight: FontWeight.w800,
                      letterSpacing: -0.8,
                    ),
              ),
              const SizedBox(height: KadivoxTokens.space8),
              Text(
                'Mobile Companion for AI Coding Agents',
                textAlign: TextAlign.center,
                style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                      color: KadivoxTokens.darkTextSecondary,
                      fontSize: 15,
                    ),
              ),
              const SizedBox(height: KadivoxTokens.space32),
              // Core Purpose Card
              Container(
                padding: const EdgeInsets.all(KadivoxTokens.space16),
                decoration: BoxDecoration(
                  color: KadivoxTokens.darkSurface,
                  borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
                  border: Border.all(color: KadivoxTokens.darkBorder),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        const Icon(Icons.info_outline, size: 18, color: KadivoxTokens.primaryBlue),
                        const SizedBox(width: 8),
                        Text(
                          'Kadivox Desktop Required',
                          style: Theme.of(context).textTheme.titleLarge?.copyWith(fontSize: 14),
                        ),
                      ],
                    ),
                    const SizedBox(height: 8),
                    Text(
                      'Kadivox monitors supported local agents (such as Claude Code) and routes permission prompts directly to your authorized device.',
                      style: Theme.of(context).textTheme.bodyMedium?.copyWith(fontSize: 13),
                    ),
                  ],
                ),
              ),
              const Spacer(flex: 3),
              // Action Buttons
              ElevatedButton(
                key: const Key('connect_desktop_button'),
                style: ElevatedButton.styleFrom(
                  backgroundColor: KadivoxTokens.primaryBlue,
                  foregroundColor: Colors.white,
                ),
                onPressed: () {
                  Navigator.of(context).push(
                    MaterialPageRoute(
                      builder: (context) => ConnectionScreen(devAuth: devAuth),
                    ),
                  );
                },
                child: const Text('Connect to Desktop'),
              ),
              const SizedBox(height: KadivoxTokens.space12),
              // Development Mode Notice
              Center(
                child: Text(
                  'Phase 05 Prototype • Production QR pairing deferred to Phase 06',
                  style: Theme.of(context).textTheme.labelSmall?.copyWith(fontSize: 11),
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
