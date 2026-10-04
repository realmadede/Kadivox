# UI Foundation

The desktop shell is rendered with Slint from `src/main.slint`. `src/themes/design-tokens.slint` defines semantic light/dark colors and shared motion durations. The window demonstrates appearance selection and Off, Ready, Active, and Paused presentation states only; it does not monitor agents or show an actual desktop overlay.

The Golos Text variable font and upstream SIL Open Font License notice are in `assets/fonts/`. Capsule geometry changes and state indicators use shared duration tokens, with an accessible reduced-motion control. System appearance starts from Slint's native palette; continuously following OS theme changes remains future work.
