# Client setup

Manual setup is a first-class target. Users will need a browser for enrollment and an OpenSSH client; VS Code users also need VS Code Desktop and Remote SSH. The intended workflow is to enroll a public key, verify host keys using a trusted distribution method, and configure SSH ProxyJump through the bastion to an authorized private workspace. Exact commands depend on unresolved authentication, host-key trust and endpoint design; no working deployment exists yet.

PowerShell or Bash bootstrap scripts, a Rust CLI and a VS Code extension are optional conveniences. Each automated workflow must have a documented manual equivalent and must never upload private keys.
