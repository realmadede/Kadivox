# Product Scope

## Foundation in This Repository
- Rust workspace with small core, broker, IPC, policy, and storage boundaries.
- A Rust + Slint desktop window and minimal CLI shell.
- A TypeScript static landing page naming only the initial platform targets.
- Architecture and security planning documents.

## Explicitly Out of Scope
No agent detection or monitoring; camera, gaze, attention, or wellness algorithms; cursor automation; permissions enforcement; licensing, payments, or accounts; production cloud APIs; update service; or Capsule workflows are implemented. Current platform integrations are limited to GNOME + Wayland appearance detection and launch-at-login, plus native window appearance notifications on Windows and macOS.

## Initial Platform Targets
Linux GNOME on Wayland, Windows, and macOS. The Linux integration is deliberately separated into GNOME, Wayland, and common Linux concerns. Other Linux desktop environments are future targets only.
