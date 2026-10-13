# Design System (initial direction)

References studied: Apple Human Interface Guidelines, Apple Developer, and the apple-design skill (WWDC *Designing Fluid Interfaces* distilled for the web). The Apple HIG site is JavaScript-rendered, so detailed HIG pages should be re-reviewed before the visual design phase. Goal: extract principles, not copy Apple's appearance.

## Principles

- **Hierarchy:** one clear primary action per view; restraint, generous whitespace.
- **Typography:** proposed brand font Golos Text (self-hosted, fallback to system fonts); limited scale; adjust tracking and leading by size.
- **Spacing:** consistent scale (4/8 pt base); touch targets at least 44 pt.
- **Materials:** subtle translucency and depth only where they aid layering; ensure contrast when transparency is reduced.
- **Motion:** respond on press, not release; interruptible, spring-based, velocity-aware; critically damped by default, bounce only after momentum gestures; symmetric enter/exit paths anchored to the source.
- **Reduced motion:** honor `prefers-reduced-motion` and platform equivalents; replace movement with fades.
- **Responsiveness:** mobile-first; fluid layouts.
- **Accessibility:** WCAG AA contrast, dynamic type/scaling, screen reader labels, keyboard support, no color-only meaning.
- **Interaction feedback:** immediate visual/haptic confirmation; clear states for pending, approved, denied, expired. Approval UI must make destructive/risky actions unambiguous.
- **Consistency:** shared tokens across web and mobile.

## Direction

Premium, minimal, modern, distinctive. Concrete palette, tokens and components are decided in a later design phase. The landing page is not part of Phase 00.
