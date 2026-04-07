# CKODEX Compliance Documentation

## Evidence-Native Engineering

This project produces verifiable evidence for every meaningful operation:

### Build Evidence
- **SBOM**: Generated at `.sbom/sbom.cdx.json` (CycloneDX format)
- **SLSA Provenance**: Generated at `.provenance/fred-hedge-fund.provenance`
- **Attestations**: in-toto attestations for build verification
- **Signatures**: Cosign signatures for all release artifacts

### Runtime Evidence
- **OpenTelemetry**: Full tracing, metrics, and logs
- **Structured Logging**: All decisions logged with context
- **Audit Trail**: Event sourcing for all portfolio operations

## SLSA Level 4 Compliance

### Requirements Met
1. ✓ Scripted build process (Dagger)
2. ✓ Source version controlled (Git)
3. ✓ Hermetic build environment (Containerized)
4. ✓ Reproducible builds
5. ✓ Build as code (Dagger Go SDK)
6. ✓ Ephemeral environment
7. ✓ Isolated build steps
8. ✓ Provenance generation

## Supply Chain Security

### Dependency Management
- All dependencies pinned in `Cargo.lock`
- Checksum verification on all crates
- `cargo audit` run on every PR

### Build Pipeline
- Dagger for portable, reproducible builds
- No business logic in GitHub Actions
- All CI/CD logic in Go (Dagger)

### Signing and Verification
- Cosign for artifact signing
- Sigstore for keyless signing
- SLSA provenance attestation

## Threat Model

### Attack Surfaces
1. **Build System**: Mitigated via Dagger, hermetic builds
2. **Dependencies**: Mitigated via pinning, audit, SBOM
3. **Secrets**: Mitigated via Vault integration
4. **API Keys**: Environment only, never committed
5. **Supply Chain**: Mitigated via SLSA L4

### Controls
- Defense in depth
- Least privilege
- Zero trust (mTLS between services)
- Workload identity (SPIFFE/SPIRE ready)

## Evidence Collection

Evidence objects can be shipped to:
- GUAC for dependency graph analysis
- OpenEvidence for compliance attestation
- Sigstore Rekor for transparency log

## Compliance Mapping

| Framework | Mapping |
|-----------|---------|
| SLSA | Level 4 |
| SSDF | Implement |
| NIST CSF | Detect, Respond |
| ISO 27001 | A.12.6, A.14.2 |
