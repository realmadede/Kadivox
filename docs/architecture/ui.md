# UI Architecture

The initial desktop UI is a single Slint window compiled from `ui/src/main.slint`. It displays Kadivox branding and a foundation-running status. It does not call shell commands, inspect processes, access the camera or cursor, or invoke privileged APIs. Future screens and components are not implemented.
