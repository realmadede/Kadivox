# Platform Interfaces

Future platform-specific implementations live behind narrow interfaces. Initial targets: Linux GNOME on Wayland, Windows, and macOS. Other Linux desktop environments are future targets only.

The capsule placement calculation accepts a primary safe-work-area, display scale, and capsule size, then targets the top center with a clamped 5vh offset. No operating-system provider currently supplies safe-area/work-area bounds. On Wayland the compositor controls toplevel placement; do not claim the current prototype can force top-center positioning. Future providers must also account for panels, macOS camera housing, DPI, and selected display.
