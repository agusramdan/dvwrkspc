# Deployment

V1 targets one management container with Rust server, embedded SQLite on a persistent Docker volume, and potentially portal, OpenSSH and Git, Docker and Dev Container tooling. Workspace containers remain separate. Persist SSH host identities as well as management data, and configure the public bastion port independently from host SSH. A concrete deployment, backup and restore procedure, Docker privilege model, isolation controls and security validation are still needed. Reverse proxy integration is optional future work.
