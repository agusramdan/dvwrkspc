# Security

The project is an early server foundation. Its planned authentication, authorization, device enrollment, SSH provisioning, and workspace isolation mechanisms have not been implemented or validated. Production deployment requires security validation.

## Security requirements

- Keep SSH private keys on client devices; enrollment must never require their upload.
- Authenticate enrollment and verify possession of the corresponding private key.
- Authorize workspace access explicitly and restrict SSH forwarding destinations.
- Isolate workspace networks and protect management services and credentials.
- Treat Docker socket access as highly privileged; do not expose it without restriction to workspaces.
- Keep host administration SSH independent from workspace access and verify SSH host keys.
- Support access revocation and audit records. Preventing new connections and terminating established sessions are separate requirements.

## Reporting

A private security reporting channel has not yet been established. Maintainers must define one before production deployment. Do not disclose sensitive exploit details in public project discussions.
