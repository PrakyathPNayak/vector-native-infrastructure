# Security Policy

## Supported Versions

| Version | Supported          |
|---------|--------------------|
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

If you discover a security vulnerability, please report it responsibly:

1. **Do not** open a public issue.
2. Email **security@vecinfra.dev** with a description of the vulnerability.
3. Include steps to reproduce, if possible.
4. We will acknowledge receipt within 48 hours.
5. We will provide a fix or mitigation plan within 7 days.

## Security Considerations

- VecInfra currently stores all data in memory with no authentication or encryption.
- It is designed for development and internal use, not public-facing production deployments.
- Always run behind a reverse proxy with TLS in any networked environment.
- Do not expose the server port directly to the internet without access controls.
