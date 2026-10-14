# Design System

## 1. Core Principles

- **Hierarchy:** One clear primary action per view; restraint, generous whitespace.
- **Typography:** Limited, readable scale; system fonts with monospace for terminal previews; clear contrast.
- **Spacing:** Strict 8pt base grid (`4`, `8`, `12`, `16`, `24`, `32`, `48`); touch targets at least 48 pt (`minTouchTarget = 48.0`).
- **Materials:** Dark, calm backgrounds with crisp border separation (`#233048`); avoid decorative clutter.
- **Accessibility:** WCAG AA contrast, readable text sizes, comfortable touch targets, no color-only meaning (always paired with clear text labels or icons).
- **Security-First Clarity:** Approval interface prioritizes decision safety and clarity over ornamentation.

---

## 2. Mobile Design Tokens (`apps/mobile/lib/theme/tokens.dart`)

### Spacing & Layout
| Token | Value | Purpose |
| :--- | :--- | :--- |
| `space4` | 4.0 pt | Micro spacing (icon-to-text, badge internal padding) |
| `space8` | 8.0 pt | Element spacing (small item gap) |
| `space12` | 12.0 pt | Card internal element spacing |
| `space16` | 16.0 pt | Screen content padding & standard container margin |
| `space24` | 24.0 pt | Section spacing |
| `space32` | 32.0 pt | Major grouping gap |
| `minTouchTarget` | 48.0 pt | Enforced minimum height/width for buttons and controls |

### Radii
| Token | Value | Purpose |
| :--- | :--- | :--- |
| `radiusSmall` | 8.0 pt | Badges, tags, code container borders |
| `radiusMedium` | 12.0 pt | Standard cards, input fields, action buttons |
| `radiusLarge` | 16.0 pt | Modal sheets, hero containers |
| `radiusPill` | 999.0 pt | Status pills, countdown timers |

### Color Palette (Dark Mode Primary)
- **Background:** `#090D14` (Deep slate night)
- **Surface:** `#111724` (Elevated card background)
- **Surface Elevated:** `#192234`
- **Border:** `#233048` (Subtle boundary lines)
- **Text Primary:** `#F8FAFC` (High-contrast body text)
- **Text Secondary:** `#94A3B8` (Captions, subtitles)
- **Text Tertiary:** `#64748B` (Metadata, digests)
- **Code Background:** `#070A0F` (Monospace terminal container)

### Semantic Status Tokens
- **Primary / Action:** `#3B82F6` (Electric Blue)
- **Success / Approved:** `#10B981` (Emerald Green) / Background: `#064E3B`
- **Danger / Deny:** `#EF4444` (Coral Red) / Background: `#450A0A`
- **Warning / Expiring:** `#F59E0B` (Amber) / Background: `#451A03`

---

## 3. Reusable UI Components

### `StatusBadge` (`apps/mobile/lib/widgets/status_badge.dart`)
Accessible status pill combining a semantic icon, high-contrast label, and subtle tinted background.
- Variants: `online`, `offline`, `pending`, `approved`, `denied`, `warning`.

### `CodePreview` (`apps/mobile/lib/widgets/code_preview.dart`)
Syntax-bounded monospace preview container.
- Formats command strings (`$ command`) and structured tool JSON with 2-space indentation.
- Includes automatic truncation warning banner when `is_truncated: true`.
- Displays prominent red security alert when a `Bash` command exceeds safe review limits:
  *"Cannot safely approve this action remotely. Command exceeds safe preview limit. Please inspect and approve on desktop."*

### `CountdownTimerWidget` (`apps/mobile/lib/widgets/countdown_timer.dart`)
Monotonic timer counting down remaining seconds until `expires_at`:
- `> 30s`: Standard blue badge.
- `15s - 30s`: Amber warning badge.
- `< 15s`: Red critical badge.
- `<= 0s`: "EXPIRED" disabled state badge.
