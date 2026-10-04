# Trust Boundaries

This file describes intended boundaries; it is not evidence that those boundaries have been fully implemented or audited.

## Current Boundary
The Slint UI receives a display-only status string from the desktop shell. It has no direct dependency on shell commands, agent processes, camera, cursor control, or privileged operating-system APIs. `kadivox-core` contains shared platform-neutral state only. Broker, IPC, policy, and storage are separate crates that currently expose no operational capability.

## Planned Flow
Future external input should be treated as untrusted at its point of entry. A platform adapter or agent adapter should parse only a narrowly defined input shape, validate it, and produce a typed request or normalized event. A broker should route only known operations; policy should make any required authorization decision; a capability-specific platform implementation should perform an explicitly bounded action. The UI should request typed operations and display outcomes, never supply an arbitrary command string.

There must be no generic `execute(command: String)` API and no path that executes agent-provided output. Sensitive operations require a documented owner, scope, user consent model, error behavior, and tests before implementation. No such future flow is implemented in this foundation.
