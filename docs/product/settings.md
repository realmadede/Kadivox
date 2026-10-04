# Kadivox Settings

## Purpose and Window

Settings is the normal desktop window for persistent configuration. It is not the future Kadivox Capsule: Settings is interactive and explicitly opened; the Capsule is a separate, glanceable desktop-presence surface and is not implemented here. The window starts at 960x680 with a 760x520 minimum. It is resizable and is not fullscreen or always-on-top.

The current Settings window is the only Kadivox top-level window in this build. Winit's current monitor is used as the initial display, with the primary monitor as fallback. On Windows and macOS, the saved frame is restored only when its monitor identity remains connected; otherwise the window is centered in the selected monitor bounds. Position is clamped to monitor bounds. Winit does not expose the usable work-area rectangle through this integration, so taskbar/dock insets are not accounted for. On GNOME + Wayland, clients cannot choose top-level window coordinates; the compositor places the window. Pointer-based monitor selection and centering in the Wayland work area are not implemented.

Move and resize events persist the frame after a short debounce. The display identity includes monitor name, position, and dimensions. A removed monitor falls back to the window's current monitor or the primary monitor. On Wayland, size and monitor identity can be saved, but exact position restore is not promised.

Preferences are written immediately to the existing local `kadivox-storage` settings file: theme, reduced motion, future desktop-presence preference, selected page, launch-at-login state, and window frame. Feedback form content is never persisted. The UI's `selected-page` property is the single navigation-selection source; each row and the shared animated selection pill derive from it. Search result selection, click navigation, arrow navigation, and the Command/Control shortcuts update that same value.

## Navigation and Search

The compact sidebar groups General, Appearance, Presence under Everyday; Agents and Notifications under Activity; Wellness and Attention under Wellbeing; Privacy & Security under Privacy; and Feedback and About under App. There is no separate Permissions category. Search matches setting names, page names, descriptions, and keywords. `Cmd+F` focuses Settings Search on macOS; `Ctrl+F` does so on Linux and Windows. `Cmd+,` / `Ctrl+,` navigates to General. Tab focuses controls; Up/Down on a focused sidebar item moves between pages, and Enter/Space activates it.

## Appearance and Motion

System, Light, and Dark apply immediately and persist. GNOME + Wayland reads `org.freedesktop.appearance/color-scheme` from `org.freedesktop.portal.Settings`: 0 means Unknown/no preference, 1 Dark, and 2 Light. Kadivox listens for the portal's `SettingChanged` signal for that namespace/key while System is selected. If the portal is unavailable or reports no preference, the native winit theme is the fallback. Windows and macOS use the native winit window theme and theme-change event. Other Linux desktop environments are not claimed as supported appearance integrations.

Reduce Motion persists locally. It shortens theme, page, and selection transitions; it does not disable state feedback or change setting behavior. The future Capsule must consume the same motion preference when implemented.

## Implemented Preferences

- **General:** Launch at login is shown only on GNOME + Wayland and manages a user-level XDG autostart entry. It starts the app only; launching Kadivox never starts an active session.
- **Presence:** Automatic, Minimal, and Hidden persist as future desktop-presence preferences. They do not create or control a Capsule in this build.
- **Agents, Notifications, Wellness, Attention:** Informational states only. No fake connections, event toggles, timers, camera access, gaze analysis, or wellness recommendations are active.
- **Privacy & Security:** Describes the implemented local-first boundary without promising unimplemented protections. No account or telemetry system is active.
- **About:** Shows product name, version, platform, build channel, proprietary status, and a real route to Feedback. No updater is implemented, so no update action is shown.

## Feedback

Feedback asks for an explicit rating and category, with optional message and email. The client sends only those form values plus app version and platform after the user selects Send Feedback. It attaches no source code, transcripts, terminal contents, screenshots, camera data, paths, commands, or usage history. Submission is enabled only when `KADIVOX_FEEDBACK_ENDPOINT` points to an HTTPS URL ending in `/v1/feedback`, or to localhost for development. Without a configured endpoint, the form explains that nothing is sent and the send action is disabled.

The Cloudflare Worker/D1 service is a local-development scaffold under `services/feedback-api/`; it is not deployed and no production endpoint exists. See that service's README for payload, validation, retention, and deployment prerequisites.
