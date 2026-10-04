# UI Architecture

The desktop application currently launches one conventional Slint Settings window. It starts at 960x680 with a 760x520 minimum and does not create a Capsule, popup, topmost window, or fullscreen surface. Settings and the future Capsule have separate product roles and must remain separate implementations.

The Settings sidebar has one selected-page property. Navigation rows, page content, search-result routing, keyboard navigation, and the shared animated selection pill derive from that value. The Rust `SettingsPage` enum validates and canonicalizes persisted page values; there are no per-row selection booleans. Hover uses a subtle surface, focus uses a visible semantic outline, and selection uses the Kadivox accent-tinted pill.

System appearance is normalized by `apps/desktop/src/platform.rs`. On GNOME + Wayland, the platform layer reads the XDG Desktop Portal Settings interface's `org.freedesktop.appearance/color-scheme` setting and watches `SettingChanged`. Values 0, 1, and 2 map to Unknown, Dark, and Light. When the portal cannot provide a preference, the native winit theme is used where available. Windows and macOS use the native winit theme and its change event. Slint receives the normalized dark/light value; it contains no GNOME-specific appearance detection.

The existing storage crate persists theme, Reduce Motion, future presence preference, selected page, launch-at-login, and window frame. Window frame saving is debounced on move/resize. Current-monitor then primary-monitor fallback is implemented; restore uses monitor identity and clamps to monitor bounds. Winit does not provide usable work-area insets here, and Wayland prohibits client-directed top-level placement, so usable-area centering and exact Wayland positioning are not claimed. No shell commands are invoked from the UI.

Only real preferences have controls. Launch-at-login is available only through the GNOME + Wayland user autostart integration; sessions remain manual. Agents, Notifications, Wellness, Attention, and Privacy & Security are informational until their behavior exists. Presence preferences persist but do not control a Capsule. Feedback submits only explicit form values to a user-configured HTTPS endpoint; without one, sending is disabled. The local Cloudflare Worker scaffold is not deployed.

Reduce Motion is persisted and consumed by shared duration tokens. Theme, page, and sidebar selection transitions shorten when enabled. No desktop analytics or automatic usage collection is active.
