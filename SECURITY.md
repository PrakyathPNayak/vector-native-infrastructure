# Security Policy

## Supported Versions

| Version | Supported          |
|---------|--------------------|
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

If you discover a security vulnerability, please report it responsibly:

1. **Do not** open a public issue.
2. Submit a private report via GitHub Security Advisories at `https://github.com/PrakyathPNayak/vector-native-infrastructure/security/advisories/new` (or contact the maintainer `PrakyathPNayak` directly via GitHub).
3. Include steps to reproduce, if possible.
4. This is a personal/development repository maintained on a best-effort basis; reports will be triaged and addressed as time permits.

## Security Considerations

- VecInfra currently stores all data in memory with no authentication, authorization, or TLS encryption.
- CORS is configured permissively (`CorsLayer::permissive()`) for local development convenience.
- It is designed for local development, prototyping, and trusted internal use — **not** public-facing production deployments.
- Always run behind a reverse proxy with TLS and access controls in any networked environment.
- Do not expose the server port directly to the internet.
