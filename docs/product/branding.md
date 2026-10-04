# Kadivox Branding

## Mark

The Kadivox mark is a geometric K built from three rounded strokes: one upright and two balanced arms. Its negative space remains open at small sizes. The mark is typographic and abstract; it does not depict a device, agent, or capability.

Canonical SVG sources live in `ui/assets/branding/`: `logo-mark.svg` is the standalone mark, `logo-wordmark.svg` is the wordmark, `logo-horizontal.svg` combines both, and `app-icon.svg` is the squircle application-icon artwork. Matching copies under `web/landing/public/branding/` are served by the static site. `web/landing/public/favicon.svg` uses the mark only. The app-icon SVG is the canonical source artwork for future Linux, Windows, and macOS raster/package variants; no platform installer icon bundles are generated yet.

## Use

- Preserve the SVG proportions; do not skew, outline, or add effects.
- Leave at least one stroke-width of clear space on every side. Prefer two stroke-widths when the layout permits.
- Use the mark at 20 px or larger in interface chrome. Below 20 px, use only the standalone mark and retain its rounded strokes.
- On light surfaces use a near-black mark; on dark surfaces use near-white. A restrained accent may indicate an interactive state, but the permanent mark is monochrome.
- The app icon places the monochrome mark on a quiet dark-green squircle. Do not add a gradient or glow.
- The desktop capsule uses the standalone mark at 20 px and Settings at 22 px; the website wordmark pairs the same mark with Golos Text.
- The favicon contains no wordmark. At 16 px and 20 px favor the standalone mark; check stroke clarity at 16, 20, 24, 32, 48, 64, 128, and 256 px.
- The wordmark is set in Golos Text at a moderate semibold weight with natural spacing. The K is not modified and the typeface is not distorted.

## Product Surfaces

The capsule is a small, transient top-of-screen surface. Settings is a conventional application window for configuration. The capsule must not become a permanent overlay simply because Kadivox is installed or launched. See [UI architecture](../architecture/ui.md) for placement, presence, and platform limitations.

The Settings palette uses muted evergreen accents with a soft mineral near-white light foundation and a charcoal dark foundation. The same semantic accent and Golos Text typography are used by the landing page; do not introduce a blue default, a second UI typeface, or capsule-specific styling into Settings.
