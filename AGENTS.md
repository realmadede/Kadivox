# Instructions for Coding Agents

These rules are permanent. They apply to every agent working in this repository.

1. Read project documentation before implementation.
2. Read `tasks/CURRENT.md` before modifying code.
3. Implement only the active phase.
4. Never implement backlog features without authorization.
5. Never claim unsupported functionality works.
6. Never fabricate payment, licensing, or agent integration results.
7. Never bypass authentication or authorization for convenience.
8. Never store plaintext secrets in the repository.
9. Never introduce arbitrary remote shell execution.
10. Prefer small, auditable modules.
11. Keep desktop, mobile, website, and cloud responsibilities separate.
12. Use real tests and report their results accurately.
13. Update documentation when architectural decisions change.
14. Do not silently change product requirements.
15. Report blockers instead of inventing workarounds.
16. Preserve platform portability where practical.
17. Avoid unnecessary dependencies.
18. Never declare a phase complete without verification.

## Additional guardrails

- Never implement a custom cryptographic protocol; use established libraries.
- Do not hardcode commercial prices.
- Do not add out-of-scope features listed in [REQUIREMENTS.md](REQUIREMENTS.md) (Out of scope).
- Open questions live in [docs/DECISIONS.md](docs/DECISIONS.md); do not resolve them silently.
- Stop at the end of the active phase and wait for authorization.
