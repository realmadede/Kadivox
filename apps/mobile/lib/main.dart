import 'package:flutter/material.dart';
import 'auth/dev_auth.dart';
import 'screens/welcome_screen.dart';
import 'theme/theme.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();

  // Initialize isolated development-only authentication provider
  final devAuth = DevAuthProvider();

  runApp(KadivoxMobileApp(devAuth: devAuth));
}

class KadivoxMobileApp extends StatelessWidget {
  final DevAuthProvider devAuth;

  const KadivoxMobileApp({
    super.key,
    required this.devAuth,
  });

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Kadivox Companion',
      debugShowCheckedModeBanner: false,
      theme: KadivoxTheme.lightTheme,
      darkTheme: KadivoxTheme.darkTheme,
      themeMode: ThemeMode.dark,
      home: WelcomeScreen(devAuth: devAuth),
    );
  }
}
