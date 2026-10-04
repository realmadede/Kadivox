# Agent Architecture

Agent-specific inputs are intended to terminate at isolated adapters. Adapters should translate supported, explicitly selected signals into normalized events and must never execute agent output. No process discovery, monitoring, adapter, or event transport exists yet. See [adapter specification](../agents/adapter-spec.md).
