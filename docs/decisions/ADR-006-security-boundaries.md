# ADR-006: Security Boundaries

**Status:** Accepted as a foundation constraint.

Keep UI separate from sensitive capabilities; route any future sensitive operation through narrow, reviewed interfaces; treat external input as untrusted; and never execute arbitrary agent-provided commands. The current repository has no such sensitive operation or capability broker implemented.
