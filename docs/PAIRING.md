# Pairing (proposed)

Not implemented. Design must use established protocols and libraries; no custom cryptography.

## Proposed flow

1. Desktop requests a short-lived, single-use pairing token from the cloud and shows it as QR/code.
2. Mobile scans it and submits its own newly generated device key (private key kept in platform secure storage).
3. Both sides display a short verification code (or equivalent) so the user can detect interception; desktop requires explicit user confirmation.
4. Cloud records the device bound to the installation; the token is invalidated.

## Identity verification

Keys per installation and per device; every live connection and decision is authenticated; decisions bound to request/session/device and expire.

## Revocation

Desktop or mobile can revoke a device; cloud drops its connections and rejects it; desktop also enforces locally.

## Recovery

Lost phone: revoke from desktop and re-pair. Lost desktop: licence recovery process unresolved (OD-10). Exact mechanisms to be fixed in a security-reviewed ADR.
