import 'package:flutter/material.dart';
import 'tokens.dart';

/// Semantic theme extension providing contrast-verified surface, border, code,
/// and status colors across both Dark and Light themes (ADR-018 / NFR-4).
@immutable
class KadivoxPalette extends ThemeExtension<KadivoxPalette> {
  final Color background;
  final Color surface;
  final Color surfaceElevated;
  final Color border;
  final Color textPrimary;
  final Color textSecondary;
  final Color textTertiary;
  final Color codeBackground;
  final Color primary;
  final Color successFg;
  final Color successSurface;
  final Color dangerFg;
  final Color dangerSurface;
  final Color warningFg;
  final Color warningSurface;

  const KadivoxPalette({
    required this.background,
    required this.surface,
    required this.surfaceElevated,
    required this.border,
    required this.textPrimary,
    required this.textSecondary,
    required this.textTertiary,
    required this.codeBackground,
    required this.primary,
    required this.successFg,
    required this.successSurface,
    required this.dangerFg,
    required this.dangerSurface,
    required this.warningFg,
    required this.warningSurface,
  });

  static const KadivoxPalette dark = KadivoxPalette(
    background: KadivoxTokens.darkBg,
    surface: KadivoxTokens.darkSurface,
    surfaceElevated: KadivoxTokens.darkSurfaceElevated,
    border: KadivoxTokens.darkBorder,
    textPrimary: KadivoxTokens.darkTextPrimary,
    textSecondary: KadivoxTokens.darkTextSecondary,
    textTertiary: KadivoxTokens.darkTextTertiary,
    codeBackground: KadivoxTokens.codeBackgroundDark,
    primary: KadivoxTokens.primaryBlue,
    successFg: KadivoxTokens.successGreen,
    successSurface: KadivoxTokens.successBg,
    dangerFg: KadivoxTokens.dangerRed,
    dangerSurface: KadivoxTokens.dangerBg,
    warningFg: KadivoxTokens.warningAmber,
    warningSurface: KadivoxTokens.warningBg,
  );

  static const KadivoxPalette light = KadivoxPalette(
    background: KadivoxTokens.lightBg,
    surface: KadivoxTokens.lightSurface,
    surfaceElevated: KadivoxTokens.lightSurfaceElevated,
    border: KadivoxTokens.lightBorder,
    textPrimary: KadivoxTokens.lightTextPrimary,
    textSecondary: KadivoxTokens.lightTextSecondary,
    textTertiary: KadivoxTokens.lightTextTertiary,
    codeBackground: KadivoxTokens.codeBackgroundLight,
    primary: KadivoxTokens.primaryBlueHover,
    successFg: Color(0xFF047857),
    successSurface: Color(0xFFD1FAE5),
    dangerFg: KadivoxTokens.dangerRedDark,
    dangerSurface: Color(0xFFFEE2E2),
    warningFg: Color(0xFFB45309),
    warningSurface: Color(0xFFFEF3C7),
  );

  static KadivoxPalette of(BuildContext context) {
    return Theme.of(context).extension<KadivoxPalette>() ?? dark;
  }

  @override
  KadivoxPalette copyWith({
    Color? background,
    Color? surface,
    Color? surfaceElevated,
    Color? border,
    Color? textPrimary,
    Color? textSecondary,
    Color? textTertiary,
    Color? codeBackground,
    Color? primary,
    Color? successFg,
    Color? successSurface,
    Color? dangerFg,
    Color? dangerSurface,
    Color? warningFg,
    Color? warningSurface,
  }) {
    return KadivoxPalette(
      background: background ?? this.background,
      surface: surface ?? this.surface,
      surfaceElevated: surfaceElevated ?? this.surfaceElevated,
      border: border ?? this.border,
      textPrimary: textPrimary ?? this.textPrimary,
      textSecondary: textSecondary ?? this.textSecondary,
      textTertiary: textTertiary ?? this.textTertiary,
      codeBackground: codeBackground ?? this.codeBackground,
      primary: primary ?? this.primary,
      successFg: successFg ?? this.successFg,
      successSurface: successSurface ?? this.successSurface,
      dangerFg: dangerFg ?? this.dangerFg,
      dangerSurface: dangerSurface ?? this.dangerSurface,
      warningFg: warningFg ?? this.warningFg,
      warningSurface: warningSurface ?? this.warningSurface,
    );
  }

  @override
  KadivoxPalette lerp(ThemeExtension<KadivoxPalette>? other, double t) {
    if (other is! KadivoxPalette) return this;
    return KadivoxPalette(
      background: Color.lerp(background, other.background, t)!,
      surface: Color.lerp(surface, other.surface, t)!,
      surfaceElevated: Color.lerp(surfaceElevated, other.surfaceElevated, t)!,
      border: Color.lerp(border, other.border, t)!,
      textPrimary: Color.lerp(textPrimary, other.textPrimary, t)!,
      textSecondary: Color.lerp(textSecondary, other.textSecondary, t)!,
      textTertiary: Color.lerp(textTertiary, other.textTertiary, t)!,
      codeBackground: Color.lerp(codeBackground, other.codeBackground, t)!,
      primary: Color.lerp(primary, other.primary, t)!,
      successFg: Color.lerp(successFg, other.successFg, t)!,
      successSurface: Color.lerp(successSurface, other.successSurface, t)!,
      dangerFg: Color.lerp(dangerFg, other.dangerFg, t)!,
      dangerSurface: Color.lerp(dangerSurface, other.dangerSurface, t)!,
      warningFg: Color.lerp(warningFg, other.warningFg, t)!,
      warningSurface: Color.lerp(warningSurface, other.warningSurface, t)!,
    );
  }
}

/// Reduced-motion helper honoring NFR-4 system accessibility preferences.
class KadivoxMotion {
  static Duration duration(BuildContext context, Duration normal) {
    final reduceMotion = MediaQuery.maybeDisableAnimationsOf(context) ?? false;
    return reduceMotion ? Duration.zero : normal;
  }
}

class KadivoxTheme {
  static ThemeData get darkTheme {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      scaffoldBackgroundColor: KadivoxTokens.darkBg,
      extensions: const <ThemeExtension<dynamic>>[KadivoxPalette.dark],
      colorScheme: const ColorScheme.dark(
        primary: KadivoxTokens.primaryBlue,
        onPrimary: Colors.white,
        surface: KadivoxTokens.darkSurface,
        onSurface: KadivoxTokens.darkTextPrimary,
        error: KadivoxTokens.dangerRed,
        onError: Colors.white,
      ),
      dividerColor: KadivoxTokens.darkBorder,
      appBarTheme: const AppBarTheme(
        backgroundColor: KadivoxTokens.darkBg,
        foregroundColor: KadivoxTokens.darkTextPrimary,
        elevation: 0,
        scrolledUnderElevation: 0,
        centerTitle: false,
      ),
      cardTheme: CardThemeData(
        color: KadivoxTokens.darkSurface,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
          side: const BorderSide(color: KadivoxTokens.darkBorder, width: 1),
        ),
      ),
      elevatedButtonTheme: ElevatedButtonThemeData(
        style: ElevatedButton.styleFrom(
          elevation: 0,
          minimumSize: const Size(double.infinity, KadivoxTokens.minTouchTarget),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
          ),
          textStyle: const TextStyle(fontWeight: FontWeight.w600, fontSize: 15, letterSpacing: -0.1),
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          minimumSize: const Size(double.infinity, KadivoxTokens.minTouchTarget),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
          ),
          side: const BorderSide(color: KadivoxTokens.darkBorder),
          textStyle: const TextStyle(fontWeight: FontWeight.w600, fontSize: 15, letterSpacing: -0.1),
        ),
      ),
      textTheme: const TextTheme(
        headlineMedium: TextStyle(
          fontSize: 26,
          fontWeight: FontWeight.w700,
          color: KadivoxTokens.darkTextPrimary,
          letterSpacing: -0.6,
          height: 1.2,
        ),
        titleLarge: TextStyle(
          fontSize: 17,
          fontWeight: FontWeight.w600,
          color: KadivoxTokens.darkTextPrimary,
          letterSpacing: -0.25,
          height: 1.3,
        ),
        bodyLarge: TextStyle(
          fontSize: 15,
          color: KadivoxTokens.darkTextPrimary,
          height: 1.5,
        ),
        bodyMedium: TextStyle(
          fontSize: 14,
          color: KadivoxTokens.darkTextSecondary,
          height: 1.45,
        ),
        labelSmall: TextStyle(
          fontSize: 12,
          fontWeight: FontWeight.w500,
          color: KadivoxTokens.darkTextTertiary,
          height: 1.35,
        ),
      ),
    );
  }

  static ThemeData get lightTheme {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.light,
      scaffoldBackgroundColor: KadivoxTokens.lightBg,
      extensions: const <ThemeExtension<dynamic>>[KadivoxPalette.light],
      colorScheme: const ColorScheme.light(
        primary: KadivoxTokens.primaryBlueHover,
        onPrimary: Colors.white,
        surface: KadivoxTokens.lightSurface,
        onSurface: KadivoxTokens.lightTextPrimary,
        error: KadivoxTokens.dangerRedDark,
        onError: Colors.white,
      ),
      dividerColor: KadivoxTokens.lightBorder,
      appBarTheme: const AppBarTheme(
        backgroundColor: KadivoxTokens.lightBg,
        foregroundColor: KadivoxTokens.lightTextPrimary,
        elevation: 0,
        scrolledUnderElevation: 0,
        centerTitle: false,
      ),
      cardTheme: CardThemeData(
        color: KadivoxTokens.lightSurface,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
          side: const BorderSide(color: KadivoxTokens.lightBorder, width: 1),
        ),
      ),
      elevatedButtonTheme: ElevatedButtonThemeData(
        style: ElevatedButton.styleFrom(
          elevation: 0,
          minimumSize: const Size(double.infinity, KadivoxTokens.minTouchTarget),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
          ),
          textStyle: const TextStyle(fontWeight: FontWeight.w600, fontSize: 15, letterSpacing: -0.1),
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          minimumSize: const Size(double.infinity, KadivoxTokens.minTouchTarget),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(KadivoxTokens.radiusMedium),
          ),
          side: const BorderSide(color: KadivoxTokens.lightBorder),
          textStyle: const TextStyle(fontWeight: FontWeight.w600, fontSize: 15, letterSpacing: -0.1),
        ),
      ),
      textTheme: const TextTheme(
        headlineMedium: TextStyle(
          fontSize: 26,
          fontWeight: FontWeight.w700,
          color: KadivoxTokens.lightTextPrimary,
          letterSpacing: -0.6,
          height: 1.2,
        ),
        titleLarge: TextStyle(
          fontSize: 17,
          fontWeight: FontWeight.w600,
          color: KadivoxTokens.lightTextPrimary,
          letterSpacing: -0.25,
          height: 1.3,
        ),
        bodyLarge: TextStyle(
          fontSize: 15,
          color: KadivoxTokens.lightTextPrimary,
          height: 1.5,
        ),
        bodyMedium: TextStyle(
          fontSize: 14,
          color: KadivoxTokens.lightTextSecondary,
          height: 1.45,
        ),
        labelSmall: TextStyle(
          fontSize: 12,
          fontWeight: FontWeight.w500,
          color: KadivoxTokens.lightTextTertiary,
          height: 1.35,
        ),
      ),
    );
  }
}
