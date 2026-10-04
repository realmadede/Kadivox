# ADR-004: Agent Adapter Boundary

**Status:** Accepted as an architectural direction.

Future agent integrations should convert supported source-specific signals into normalized Kadivox events through isolated adapters. No adapters, discovery, or monitoring are implemented. Agents do not receive a command-execution interface.
