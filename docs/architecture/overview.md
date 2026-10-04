# Architecture Overview

The current workspace has a small dependency direction: `kadivox-core` holds platform-neutral shell types; `broker`, `ipc`, `policy`, and `storage` depend on core and do not call one another. The desktop shell depends on core and Slint. The UI has no operating-system capability API.

This is a boundary scaffold, not a running service architecture. No IPC transport, persistence, policy decisions, agent adapter, or privileged operation exists. Future platform integrations should be isolated behind interfaces and expose narrow requests through reviewed broker/policy boundaries. See [trust boundaries](../security/trust-boundaries.md).
