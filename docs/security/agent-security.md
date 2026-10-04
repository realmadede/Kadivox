# Agent Security

No agent integration or process monitoring exists. Future agent signals and output are untrusted input: parse bounded data, avoid interpreting text as commands, and do not execute agent output. Each adapter should document its source, permissions, supported signals, failure modes, and data handling. Agent adapters must normalize events rather than grant agents access to Kadivox capabilities.
