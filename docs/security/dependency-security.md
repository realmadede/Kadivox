# Dependency Security

Dependency controls are a foundation, not a guarantee. CI is intended to run Rust formatting, checks, tests, clippy, `cargo audit`, and `cargo deny`; versions and policy should be reviewed as the dependency graph grows. The npm lockfile pins the static site's dependency graph.

Review new dependencies for maintenance, license, transitive footprint, platform behavior, and network or filesystem access. Prefer a small dependency set, keep lockfiles reviewed, and update vulnerable packages promptly. Automated scanners can miss issues and produce false positives; document any accepted exception with scope and expiry. No dependency scan has been run for Rust locally because Cargo is unavailable in this environment.
