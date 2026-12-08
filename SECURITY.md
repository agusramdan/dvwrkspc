# Security

Security mechanisms are planned, not implemented or validated. Production use requires independent security validation. Never upload private SSH keys: keys remain on client devices. Enrollment must authenticate users and prove possession of the private key. Explicitly authorize workspace access, restrict forwarding destinations, isolate workspace networks and protect management services. Docker socket access grants highly privileged host control and must not be exposed unrestricted to workspaces. Keep host SSH administration independent. Verify SSH host keys, support revocation and audit access. Revocation of new connections and termination of existing sessions are separate requirements.

A security reporting channel is not yet established; a maintainer must define one before production deployment. Avoid posting sensitive exploit details publicly.
