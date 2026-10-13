# Testing

Tests must be real; report actual results. No component currently has tests.

| Component | Requirements |
|---|---|
| Website | Type check, lint, unit tests, responsive/accessibility checks, OS-detection tests incl. manual override and unavailable-installer behavior. |
| Desktop | `cargo fmt`, `clippy`, unit tests, adapter tests against real or recorded agent output, platform-abstraction tests. |
| Mobile | `flutter analyze`, unit and widget tests, pairing-gate tests, device tests on Android and iOS. |
| Cloud | Unit tests, Workers runtime tests, D1 migration tests, atomic allocation tests, webhook verification tests, Durable Object connection tests. |
| Protocol | Schema validation, versioning, cross-language conformance. |
| Security | Auth/authorization negative tests, replay/expiry tests, revocation tests. |
| End-to-end | Pairing, approval round-trip, cancellation, revocation, across networks. |

Payment and agent integrations must never be mocked and reported as verified.
