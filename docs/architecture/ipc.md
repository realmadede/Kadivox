# IPC Boundary

`crates/ipc` reserves a boundary for future local process communication. No transport, socket, serialization format, listener, or endpoint is implemented. Any future design must authenticate peers as appropriate, validate bounded messages, define versioning and failure behavior, and be reviewed against `docs/security/ipc-security.md` before use.
