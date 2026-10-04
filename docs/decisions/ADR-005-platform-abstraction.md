# ADR-005: Platform Abstraction

**Status:** Accepted as an architectural direction.

Keep operating-system-specific behavior behind platform interfaces. Initial targets are Linux GNOME on Wayland, Windows, and macOS. Linux is separated into GNOME integration, Wayland integration, and shared Linux functionality. Other Linux desktop environments are future targets.
