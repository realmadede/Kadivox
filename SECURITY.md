# Security

> Proposed security model. Not implemented or audited.

## Trust boundaries

1. Agent <-> desktop service (same machine; local trust, least privilege).
2. Desktop <-> cloud (untrusted network; authenticated, encrypted).
3. Mobile <-> cloud (untrusted network; authenticated, encrypted).
4. Browser <-> website/admin (untrusted; strong admin auth).
5. Payment provider <-> cloud (webhook authenticity must be verified).

## Threat assumptions

- Network attackers can observe/modify traffic.
- A stolen or lost phone is possible; revocation must work.
- A compromised cloud should ideally not be able to approve agent actions undetected (see ADR-007, open).
- QR codes/pairing codes can be shoulder-surfed or phished.
- Users' local machines are trusted only as far as the OS user account.

## Principles

- Use established protocols and libraries (TLS, vetted crypto libs, platform secure storage); no custom cryptographic protocol.
- Desktop makes outbound connections only.
- Approvals bind to a specific request, session and device, and are single-use and time-limited.
- Least data: Kadivox never receives AI provider credentials.
- Admin: strong authentication (MFA), authorization, audit log.

## Prohibited shortcuts

- Plaintext secrets in the repo or logs.
- Disabled authentication or "dev bypass" in production paths.
- Arbitrary remote shell/command execution.
- Trusting OS detection or client-supplied platform for licensing.
- Fabricated payment or licence verification.
- Home-made cryptography.

## Reporting

Report vulnerabilities privately to the maintainers (contact channel pending). Do not open public issues.
