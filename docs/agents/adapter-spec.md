# Agent Adapter Specification

## Status
Planning only. No discovery, monitoring, event ingestion, or adapters are implemented. Adapters must not execute agent output or issue arbitrary operating-system commands.

## Intended Responsibility
Each future integration implements a narrow adapter that converts supported agent-specific behavior into normalized Kadivox events. The adapter boundary should identify its input source and required permissions, validate and bound external data, map only explicitly supported signals, and report unsupported or ambiguous states without fabricating certainty. Normalization does not imply that every provider exposes every event.

## Planned Normalized Events
- `AGENT_DISCOVERED`
- `AGENT_STARTED`
- `AGENT_WORKING`
- `AGENT_WAITING_APPROVAL`
- `AGENT_ASKING_QUESTION`
- `AGENT_ERROR`
- `AGENT_COMPLETED`
- `AGENT_STOPPED`
- `AGENT_RATE_LIMITED`

An event schema, source trust model, lifecycle semantics, versioning strategy, and privacy review remain future design work.
