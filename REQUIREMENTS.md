# Requirements

## Functional

- FR-1 Secure device pairing between mobile and an authorized desktop installation.
- FR-2 Connected-computer status.
- FR-3 Agent session monitoring (for supported agents only).
- FR-4 Approve or deny agent permission requests.
- FR-5 Respond to agent questions.
- FR-6 Cancel supported agent work.
- FR-7 Remote connectivity across networks (managed or self-hosted Cloudflare relay + opportunistic LAN).
- FR-8 Mobile notifications.
- FR-9 Linux keep-awake controls.
- FR-10 Device revocation.
- FR-11 Minimal local activity history on desktop.
- FR-12 Website: OS-aware installer prioritization with manual platform override; unavailable installers never shown as downloads.
- FR-13 Free and open-source distribution under the MIT License across desktop, mobile, protocol, cloud relay, and web (supersedes commercial entitlement gating per `ADR-019`).
- FR-14 Anonymous release download metrics (optional, non-identifying).
- FR-15 *(Retired by `ADR-019` — commercial pricing and entitlement admin portal removed under Model B).*
- FR-16 Mobile app free to download and build from source; no agent control until cryptographically paired.

## Nonfunctional

- NFR-1 Users never share AI provider credentials with Kadivox.
- NFR-2 Established security libraries only; no custom crypto.
- NFR-3 Lightweight desktop background service.
- NFR-4 Accessibility, reduced-motion, and reduced-transparency support ([docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md)).
- NFR-5 Portability: desktop OS-specific code isolated.
- NFR-6 Minimal dependencies.
- NFR-7 Users need no account, registration, or licence activation to install, self-host, or pair Kadivox.
- NFR-8 Real, honestly reported tests.

## Future / out of scope

Not to be built without explicit authorization: remote shell access, remote desktop streaming, general file browsing, cursor sharing, wellness reminders, desktop notch-like UI, arbitrary computer administration, unsupported agent integrations.

## Unresolved

See [docs/DECISIONS.md](docs/DECISIONS.md) (Open decisions).
