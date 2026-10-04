# IPC Security

There is no IPC transport in the current repository. A future local IPC design must specify peer authentication, endpoint permissions, message size limits, schema validation, protocol versioning, replay and resource-exhaustion considerations, and safe failure behavior. The UI must not be given a general-purpose command endpoint. Review the threat model before choosing a transport.
