# UI Foundation

The desktop application in this phase is the normal, resizable Settings window rendered by Slint from `src/main.slint`. It has grouped navigation, live settings search, and locally persisted theme, reduced-motion, presence, selected-page, launch-at-login, and window-frame preferences. System appearance is normalized by the desktop platform layer, including the GNOME + Wayland appearance portal. This build does not create or show a floating capsule.

The Kadivox monogram, wordmark, horizontal logo, and squircle app-icon source are in `assets/branding/`. The Golos Text variable font and upstream SIL Open Font License notice are in `assets/fonts/`. Settings transitions use shared motion tokens and a persisted reduced-motion preference. See `docs/product/settings.md` for implemented behavior and platform constraints.
