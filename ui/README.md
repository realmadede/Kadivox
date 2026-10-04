# UI Foundation

The desktop shell is rendered with Slint from `src/main.slint`. `src/themes/design-tokens.slint` defines semantic light/dark colors and shared motion durations. The launcher opens a normal Settings window; a separate frameless capsule window is shown only under the configured prototype session/presence rules. Session and event states are presentation-only and do not monitor agents.

The Kadivox monogram, wordmark, horizontal logo, and squircle app-icon source are in `assets/branding/`. The Golos Text variable font and upstream SIL Open Font License notice are in `assets/fonts/`. Capsule geometry changes and state indicators use shared duration tokens, with an accessible reduced-motion control. System appearance starts from Slint's native palette; continuously following OS theme changes remains future work. The capsule placement module calculates the clamped 5vh target from safe-work-area geometry, but no platform provider currently supplies those bounds.
