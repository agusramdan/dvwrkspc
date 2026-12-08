# Workspace model

The recommended relationship is one task, one branch and one isolated workspace. Project configuration defines topology; a workspace may contain multiple containers. A reference Odoo setup includes a development container with OpenSSH, Git, tools and VS Code Remote SSH support, an Odoo application container and a PostgreSQL application database. Optional agents run in the development container. This topology is illustrative, not mandatory.

Git worktrees share repository storage and may save space; independent clones offer stronger repository separation at storage cost. The choice remains open. Workspace containers must not receive unrestricted host Docker socket access.
