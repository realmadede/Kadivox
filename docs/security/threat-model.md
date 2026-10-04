# Threat Model

## Status
Initial planning only. This is not a complete threat model, security assessment, or claim of security.

## Assets and Trust Boundaries to Assess
Potential future assets include user configuration, local event data, credentials or license material, and integrity of signed application updates. Potential untrusted inputs include agent-produced text/events, local IPC messages, downloaded manifests, and platform APIs. Relevant boundaries include UI-to-core, process-to-process IPC, adapters-to-normalized events, app-to-OS capabilities, and release infrastructure-to-installed software.

## Initial Mitigations and Open Work
The foundation keeps sensitive capabilities unimplemented and avoids an arbitrary command interface. Before adding each capability, document attacker goals, assumptions, entry points, permissions, abuse cases, and recovery behavior. Review local-user threat assumptions, compromised agent processes, malicious local IPC clients, dependency compromise, and update/release compromise. Revisit this document as architecture changes; do not treat the list as exhaustive.
