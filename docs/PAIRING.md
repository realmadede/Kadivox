# Secure Device Pairing & Identity Architecture

> **Status:** Specification (Updated following Phase 02.1 Security & Feasibility Audit).

This document defines the complete end-to-end cryptographic pairing protocol, identity management, key lifecycle, storage mechanisms, and revocation flows between **Kadivox Desktop** and **Kadivox Mobile**.

---

## 1. Cryptographic Primitives & Platform Capabilities

Per [AGENTS.md](../AGENTS.md) and [SECURITY.md](../SECURITY.md), Kadivox strictly uses established, audited cryptographic primitives. No custom protocols or home-grown cryptography are permitted.

### 1.1 Selected Algorithms
- **Long-Term Device Identity & Signing:** **Ed25519** (RFC 8032). High performance, side-channel resistant, constant-time, 128-bit security level.
- **Ephemeral Key Exchange:** **X25519** (RFC 7748). Ephemeral Diffie-Hellman key agreement for pairing session establishment.
- **Key Derivation:** **HKDF-SHA256** (RFC 5869). Extracts and expands shared secrets with context separation tags and transcript binding.
- **Symmetric Session Encryption:** **ChaCha20-Poly1305** (RFC 8439) or **AES-256-GCM**. Authenticated Encryption with Associated Data (AEAD).
- **Out-of-Band Authentication:** **Short Authentication String (SAS)**. 6-digit numeric verification code derived from the HKDF key derivation bound to the full handshake transcript to thwart Man-in-the-Middle (MITM) attacks.

### 1.2 Platform Realities & Keystore Separation

To maintain architectural integrity, key storage, key generation, signing, hardware protection, and biometrics are strictly separated:

| Component | Target Platform | Private Key Storage | Signing Execution | Hardware Isolation Tier | Biometric Gating |
|---|---|---|---|---|---|
| **Mobile App (Android 13+)** | Android API 33+ | Android Keystore | TEE Hardware KeyMint | **TEE-backed** (StrongBox vendor-dependent) | `BiometricPrompt` with `CryptoObject` |
| **Mobile App (Android 10–12)** | Android API 29–32 | `EncryptedSharedPreferences` | Software CPU (`cryptography`) | Master AES key is TEE-backed; Ed25519 key encrypted at rest | `BiometricPrompt` (software gate) |
| **Mobile App (iOS)** | iOS 15+ | iOS Keychain (`kSecAttrAccessible...`) | Software CPU (`CryptoKit`) | **Keychain ACL** (Secure Enclave does **not** support Ed25519) | `LocalAuthentication` (`LAContext`) |
| **Desktop Companion** | Linux (x86_64/aarch64) | Secret Service API or `0600` file | Software CPU (`ed25519-dalek`) | None (User-space process memory) | OS login / PAM |

#### Important Platform Constraints Verified:
1. **Apple Secure Enclave Hardware Boundary:** Apple's Secure Enclave hardware strictly supports **NIST P-256** (`secp256r1`). It does **not** support Ed25519. On iOS, Ed25519 keys are managed via CryptoKit and stored in the Keychain. Biometric authentication gates reading the Keychain item, but signing occurs in application processor RAM. (If hardware-enforced signing is ever mandated, a dual P-256 curve option would be required).
2. **Android Keystore Fragmentation:** Android Keystore added native Ed25519 support in **Android 13 (API 33)**. On Android 10–12, apps must generate Ed25519 in software and encrypt the seed at rest using an Android Keystore hardware-backed AES key (`MasterKey`).

---

## 2. End-to-End Pairing Handshake Specification

The pairing flow transforms an untrusted mobile device into an authorized remote controller through a 5-step mutual authentication handshake.

```
Desktop (Rust)                   Cloud Relay (Workers/DO)              Mobile App (Flutter)
     |                                      |                                    |
  1. Generate Ephemeral X25519              |                                    |
     Create Invitation Secret (T_invite)    |                                    |
     Register Ticket ---------------------> |                                    |
     Display QR Code (Ticket, Ephem_Pub_D)  |                                    |
     |                                      |                                    |
     |                                      | 2. Scan QR Code                    |
     |                                      |    Connect to Relay Ticket         |
     |                                      |    Generate Ephemeral X25519       |
     |                                      |<-- Send Ephem_Pub_M                |
     |<-- Forward Ephem_Pub_M ------------- |                                    |
     |                                      |                                    |
  3. Compute SharedSecret = X25519()        | 3. Compute SharedSecret = X25519() |
     Transcript = Hash(e_pub_D || e_pub_M   |    Transcript = Hash(e_pub_D || e_pub_M
                       || ticket || inst_id)|                  || ticket || inst_id)
     Derive SAS via HKDF-SHA256             |    Derive SAS via HKDF-SHA256      |
     Display SAS: [ 4 8 2 9 1 0 ]           |    Display SAS: [ 4 8 2 9 1 0 ]    |
     |                                      |                                    |
  4. User visually compares SAS on both screens                                  |
     User clicks [Authorize Device] on Desktop                                   |
     |                                      |                                    |
  5. Exchange Identities & Proofs:          |                                    |
     Encrypted(ID_pub_D, Sig_D(Transcript)) |                                    |
     --------------------------------------------------------------------------->|
     |<--------------------------------------------------------------------------+
     |   Encrypted(ID_pub_M, Sig_M(Transcript), device_name)
     |                                      |                                    |
     Verify Signatures; Register Local      | Verify Desktop Signature           |
     Register Device in D1 ---------------> | Store Desktop Long-Term Key        |
     Ticket Destroyed in D1                 | Pairing Complete                   |
```

### Detailed Steps:

#### Step 1: Invitation Generation (Desktop)
1. Desktop generates an ephemeral X25519 keypair `(e_priv_D, e_pub_D)`.
2. Desktop generates a 128-bit CSPRNG invitation secret $T_{\text{invite}}$ (base32-encoded, 26 characters).
3. Desktop contacts Cloudflare Worker: `POST /v1/pairing/ticket` with `{ installation_id, e_pub_D_hash, expires_in_seconds: 300 }`.
4. Cloud returns a short-lived `ticket_id` (UUIDv4) valid for **5 minutes**.
5. Desktop displays a QR code on screen containing:
   ```json
   {
     "kadivox_pair": "v1",
     "ticket": "8f3b610c-9b88-4384-9842-89d123456789",
     "e_pub_D": "base64_x25519_desktop_ephemeral_key",
     "t_invite": "N4ZXG3DFMZXW6YTB",
     "inst_id": "inst_019345a6-xxxx"
   }
   ```
   *Manual Code Fallback:* A 6-character alphanumeric code is displayed alongside the QR code. Cloudflare Workers enforce aggressive rate limiting (maximum 3 failed attempts per IP/ticket before burning the ticket permanently) to defend against the ~31 bits of entropy in a 6-character code.

#### Step 2: Rendezvous & Ephemeral Key Exchange (Mobile)
1. Mobile app scans the QR code, parses the payload, and validates `kadivox_pair == "v1"`.
2. Mobile generates its own ephemeral X25519 keypair `(e_priv_M, e_pub_M)`.
3. Mobile connects to `wss://relay.kadivox.com/pairing/{ticket}` and transmits `e_pub_M`.
4. Cloud Relay delivers `e_pub_M` to Desktop.

#### Step 3: Transcript Hash & Short Authentication String (SAS) Derivation
Both sides independently compute the Diffie-Hellman shared secret:
$$\text{SharedSecret} = \text{X25519}(\text{priv}_{\text{local}}, \text{pub}_{\text{peer}})$$

Both sides compute the full **Handshake Transcript Hash**:
$$\text{Transcript} = \text{SHA256}(e\_pub\_D \mathbin{\Vert} e\_pub\_M \mathbin{\Vert} \text{ticket\_id} \mathbin{\Vert} \text{installation\_id})$$

Both sides extract the pseudo-random key (`PRK`) and expand the SAS:
$$\text{PRK} = \text{HKDF-Extract}(\text{salt} = T_{\text{invite}}, \text{IKM} = \text{SharedSecret})$$
$$\text{SAS\_Bytes} = \text{HKDF-Expand}(\text{PRK}, \text{info} = \text{"kadivox-pairing-sas-v1:"} \mathbin{\Vert} \text{Transcript}, \text{length} = 4)$$
$$\text{SAS\_Code} = (\text{SAS\_Bytes} \pmod{1000000}) \quad \text{(Formatted as 6 digits: e.g. 482-910)}$$

*Why Transcript Binding Matters:* If an active attacker attempts to inject their own ephemeral key, the transcript hash differs, causing the SAS code on both screens to mismatch with probability $1 - 10^{-6}$ (99.9999%).

#### Step 4: Out-of-Band SAS Verification (Desktop Authorization Gate)
- Both Desktop and Mobile screens display the 6-digit code.
- Desktop displays: *"Does this code match your mobile screen: [ 482 - 910 ]? [Confirm] [Reject]"*.
- Pairing halts until the user sitting at the workstation clicks **Confirm**.

#### Step 5: Mutual Authentication & Long-Term Key Exchange
1. Both sides derive a symmetric pairing session key:
   $$\text{SessionKey} = \text{HKDF-Expand}(\text{PRK}, \text{info} = \text{"kadivox-pairing-encryption:"} \mathbin{\Vert} \text{Transcript}, \text{length} = 32)$$
2. Desktop signs the `Transcript` using its long-term Ed25519 private key: $\text{Sig}_D = \text{Sign}(ID\_priv\_D, \text{Transcript})$.
3. Mobile signs the `Transcript` using its long-term Ed25519 private key: $\text{Sig}_M = \text{Sign}(ID\_priv\_M, \text{Transcript})$.
4. Both sides exchange encrypted payloads containing their public keys and signatures using ChaCha20-Poly1305 with `SessionKey`.
5. Desktop verifies $\text{Sig}_M$ against $ID\_pub\_M$; Mobile verifies $\text{Sig}_D$ against $ID\_pub\_D$.
6. Desktop stores `(device_id, device_name, ID_pub_M)` in `~/.local/share/kadivox/authorized_devices.json`.
7. Desktop sends signed authorization to Cloudflare D1 to bind the device. The ticket is immediately destroyed in D1.

---

## 3. Threat Analysis & Entropy Demarcation

To prevent cryptographic and security confusion, Kadivox strictly distinguishes between three different secrets used during the pairing process:

| Secret Identifier | Length & Format | Entropy | Purpose & Threat Model |
|---|---|---|---|
| **Invitation Secret ($T_{\text{invite}}$)** | 128-bit CSPRNG (26 base32 chars) | **128 bits** | Included inside the QR code. Acts as the salt for HKDF extraction. Completely immune to online brute force ($2^{128}$ space). |
| **Short Authentication String (SAS)** | 6-digit decimal string (`000000`–`999999`) | **$\approx 19.93$ bits** ($\log_2 10^6$) | Displayed simultaneously on Desktop and Mobile screens. Human-verified out-of-band to detect active MITM attacks. False-acceptance probability is exactly $10^{-6}$ (99.9999% detection rate). |
| **Manual Pairing Code (Fallback)** | 6-character alphanumeric (`[0-9A-Z]`) | **$\approx 31.02$ bits** ($\log_2 36^6$) | Used only when camera QR scanning is unavailable. Maps to the cloud rendezvous ticket. Guarded by strict edge rate-limiting. |

### 3.1 Protection of Manual Alphanumeric Codes (~31.02 bits)
Because 31 bits of entropy is vulnerable to automated distributed brute force if left unguarded, Cloudflare Workers enforce:
1. **Ticket Destruction:** The ticket is permanently burned after **3 failed attempts**.
2. **IP Rate Limiting:** Maximum 5 ticket rendezvous attempts per IP per 15 minutes.
3. **Strict Ephemeral Expiry:** All pairing tickets expire after 5 minutes (300 seconds).
4. **Desktop Authorization Requirement:** Even if an attacker guessed the code, pairing cannot complete without the user sitting at the desktop visually confirming the 6-digit SAS (~19.93 bits) and clicking **Confirm**.

### 3.2 Man-in-the-Middle (Cloud Relay Compromise)
- If the Cloud Relay is compromised and intercepts the connection, it must generate separate ephemeral keys for Desktop and Mobile.
- Because the transcript includes the public keys and the shared secret includes $T_{\text{invite}}$, the attacker cannot cause the SAS codes to match.
- The user sees mismatched codes on screen and clicks **Reject** on Desktop.

---

## 4. Device Revocation & Edge Cases

### 4.1 Revocation Procedure
1. User opens Desktop settings UI, selects the device, and clicks **Revoke**.
2. Desktop companion deletes the mobile public key from local storage.
3. Desktop dispatches a signed `device.revocation` message to Cloudflare D1.
4. Cloud Relay drops any active WebSocket for that device and rejects future connection handshakes.
5. Even if the cloud relay fails to drop the connection, the desktop companion rejects any incoming decision signed by the revoked device key.

### 4.2 Lost or Replaced Phones
- If a phone is lost or replaced, the user revokes the old device from Kadivox Desktop settings and scans a new pairing QR code with the new phone.
- Re-pairing issues a new `device_id` and registers the new device's public key.
