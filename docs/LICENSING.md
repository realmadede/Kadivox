# Licensing & Open-Source Governance

> **Status:** Active (`ADR-019` — Model B: 100% Free & Open Source under the MIT License).

## 1. Repository License

- All Kadivox source code (`apps/desktop`, `apps/mobile`, `apps/web`, `services/cloud`, `packages/protocol`, and documentation) is free and open-source software released under the **MIT License** ([LICENSE](../LICENSE)).
- There are **no paid desktop licences, entitlement paywalls, activation caps, or checkout requirements**.
- Developers may install official signed releases, audit and compile every component from source, or self-host their own Cloudflare Workers + Durable Objects + D1 relay instance.
- Mobile and desktop applications require zero user accounts; agent control requires cryptographic pairing with an authorized workstation ([PAIRING.md](PAIRING.md)).

## 2. Third-Party Open-Source Attribution (`ADR-018`)

- **`0kzh/glisse` (MIT License):** Adopted for focal interactive controls in `apps/web` (Phase 08). Preserve upstream MIT copyright notice in `apps/web` dependencies.
- **`heydamir/unslop` (CC BY 4.0):** Design-redline review methodology by Damir Sokolovsky (`https://github.com/heydamir/unslop`), licensed under Creative Commons Attribution 4.0 International. Attribution is maintained in [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) and here whenever its methodology or skill material is referenced or adapted.
