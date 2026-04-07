# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

Please report security vulnerabilities to the maintainers privately.
Do not open public issues for security problems.

## CKODEX Compliance

This project follows strict CKODEX security principles:

- **SLSA Level 4** supply chain security
- **Evidence-native** engineering with attestations
- **Zero Trust** architecture with mTLS
- **No secrets** in code or configuration files

## Security Measures

1. All dependencies pinned with checksum verification
2. SBOM generated at build time (Syft/CycloneDX)
3. Attestations via in-toto and SLSA provenance
4. Signatures via Sigstore/cosign
5. No mock dependencies in production
6. Full OpenTelemetry instrumentation

## Audit

Security audits are run automatically on every PR via:
- `cargo audit` for Rust dependency vulnerabilities
- SLSA provenance generation
- SBOM generation and validation
