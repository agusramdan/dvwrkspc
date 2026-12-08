# SSH public key provisioning

The planned manager provisions authorized public keys for the bastion and workspaces according to explicit access policies, without rebuilding workspace containers. Consider AuthorizedKeysFile first and AuthorizedKeysCommand when needed, with per-key forwarding restrictions and PermitOpen. The exact implementation is unresolved. Revocation must block new access; terminating already established sessions is a distinct capability with separate semantics and tests. Audit changes and protect provisioning against races and unauthorized updates.
