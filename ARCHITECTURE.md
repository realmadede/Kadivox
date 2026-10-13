# Architecture

> Proposed architecture. Nothing is implemented in Phase 00.

## Components and responsibilities

| Component | Owns | Must not |
|---|---|---|
| Desktop companion (Rust) | Agent adapters, local session state, keep-awake, pairing on the computer side, local activity history, outbound connection to cloud | Expose an inbound listener to the internet; run arbitrary commands |
| Mobile app (Flutter) | Pairing, status, approvals/denials, answers, cancel, notifications UI, device revocation | Control agents before pairing |
| Cloud (Workers, DO, D1, R2) | Relay/rendezvous of authenticated live connections, licensing records, entitlements, download/release metadata, installer storage, admin | Hold AI provider credentials; see decrypted agent content if end-to-end protection is adopted (see ADR-007) |
| Website (Next.js) | Marketing, OS-aware downloads, purchase flow, admin portal | Treat OS detection as security |
| Protocol package | Versioned message schemas shared across components | Contain business logic |

## Data flow (proposed)

```
Agent (local) <-> Desktop adapter <-> Desktop service
                                          |  outbound, authenticated
                                          v
                            Cloud (Worker + Durable Object)
                                          ^
                                          |  authenticated
                                     Mobile app
```

1. Desktop and mobile each open outbound connections to the cloud; a Durable Object per paired desktop relays messages.
2. Permission requests flow agent -> desktop -> cloud -> mobile; decisions flow back along the same path.
3. Licensing and downloads flow website <-> cloud (D1/R2) independently of live relay.

## Platform strategy

- Desktop: Linux first; OS-specific code (keep-awake, autostart, notifications, packaging) isolated behind traits/modules so Windows and macOS can be added.
- Mobile: single Flutter codebase; platform channels only where necessary (push, secure storage).
- Cloudflare-compatible web and cloud deployment.

## Boundaries

- Responsibilities stay separated per [AGENTS.md](AGENTS.md) rule 11.
- Shared contracts live only in `packages/protocol`.
- Real-time connectivity is a proposal pending a prototype (ADR-005).

See [SECURITY.md](SECURITY.md), [docs/API.md](docs/API.md), [docs/DATABASE.md](docs/DATABASE.md), [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md).
