# AI agent integration

External agents such as Hermes and Codex CLI are optional consumers of the planned workspace management API, not core dependencies. Authentication, scoped authorization, audit and lifecycle semantics must be designed before implementation. Workspace agents must not receive unrestricted host Docker socket access.
