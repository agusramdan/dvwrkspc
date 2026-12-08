# SSH bastion

Reuse OpenSSH, not a custom SSH server. A configurable public port such as 2222 supports standard ProxyJump to private workspace endpoints. Enforce workspace-specific forwarding permissions using existing OpenSSH mechanisms such as PermitOpen where appropriate. Persist bastion host identities across restarts; verify host keys. Host SSH administration remains separate. Authorization details, network isolation and trusted host key distribution remain open and must be tested before production.
