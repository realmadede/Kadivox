import 'package:flutter/material.dart';

/// Kadivox Design Tokens: Spacing, Radii, Colors, and Typography
class KadivoxTokens {
  // Spacing (8pt base grid)
  static const double space4 = 4.0;
  static const double space8 = 8.0;
  static const double space12 = 12.0;
  static const double space16 = 16.0;
  static const double space20 = 20.0;
  static const double space24 = 24.0;
  static const double space32 = 32.0;
  static const double space40 = 40.0;
  static const double space48 = 48.0;

  // Minimum touch target size
  static const double minTouchTarget = 48.0;

  // Corner radii
  static const double radiusSmall = 8.0;
  static const double radiusMedium = 12.0;
  static const double radiusLarge = 16.0;
  static const double radiusPill = 999.0;

  // Dark Theme Palette
  static const Color darkBg = Color(0xFF090D14);
  static const Color darkSurface = Color(0xFF111724);
  static const Color darkSurfaceElevated = Color(0xFF192234);
  static const Color darkBorder = Color(0xFF233048);
  static const Color darkTextPrimary = Color(0xFFF8FAFC);
  static const Color darkTextSecondary = Color(0xFF94A3B8);
  static const Color darkTextTertiary = Color(0xFF64748B);

  // Light Theme Palette
  static const Color lightBg = Color(0xFFF8FAFC);
  static const Color lightSurface = Color(0xFFFFFFFF);
  static const Color lightSurfaceElevated = Color(0xFFF1F5F9);
  static const Color lightBorder = Color(0xFFE2E8F0);
  static const Color lightTextPrimary = Color(0xFF0F172A);
  static const Color lightTextSecondary = Color(0xFF475569);
  static const Color lightTextTertiary = Color(0xFF94A3B8);

  // Semantic Status Colors
  static const Color primaryBlue = Color(0xFF3B82F6);
  static const Color primaryBlueHover = Color(0xFF2563EB);

  static const Color successGreen = Color(0xFF10B981);
  static const Color successBg = Color(0xFF064E3B);

  static const Color dangerRed = Color(0xFFEF4444);
  static const Color dangerRedDark = Color(0xFFDC2626);
  static const Color dangerBg = Color(0xFF450A0A);

  static const Color warningAmber = Color(0xFFF59E0B);
  static const Color warningBg = Color(0xFF451A03);

  // Monospace Code Background
  static const Color codeBackgroundDark = Color(0xFF070A0F);
  static const Color codeBackgroundLight = Color(0xFFEDF2F7);
}
