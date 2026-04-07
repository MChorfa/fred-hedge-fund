# Architecture Decision Records

## ADR-001: Rust Migration

**Status**: Accepted  
**Date**: 2026-04-06

### Context

The original `ai-hedge-fund` was written in Python. For CKODEX compliance and production-grade reliability, a migration to Rust was necessary.

### Decision

Full rewrite in Rust with:
- Tokio async runtime
- Clean Architecture + Hexagonal pattern
- gRPC-first with Buf v2
- SLSA L4 supply chain security

### Consequences

- **Positive**: Memory safety, performance, strict typing, supply chain security
- **Negative**: Longer development time, smaller contributor pool

## ADR-002: Clean Architecture + Hexagonal

**Status**: Accepted  
**Date**: 2026-04-06

### Context

Need clear separation of concerns for trading system with multiple agents.

### Decision

Use Clean Architecture + Hexagonal (Ports & Adapters):
- Kernel Space: Domain logic
- Validation Space: Orchestration, policies
- Presentation Space: CLI, API
- Proof Space: Evidence, attestation

Dependencies point inward only.

## ADR-003: Evidence-Native Engineering

**Status**: Accepted  
**Date**: 2026-04-06

### Context

CKODEX requires all meaningful operations to produce verifiable evidence.

### Decision

All operations produce:
- SBOMs (Syft/CycloneDX)
- SLSA provenance
- in-toto attestations
- Cosign signatures
- OpenTelemetry traces

## ADR-004: Dagger for CI/CD

**Status**: Accepted  
**Date**: 2026-04-06

### Context

GitHub Actions alone doesn't provide hermetic builds or SLSA L4 compliance.

### Decision

Use Dagger with Go SDK:
- Portable pipelines (local, CI, CD)
- Hermetic builds
- No business logic in YAML
- Evidence generation at build time

## ADR-005: LLM Abstraction

**Status**: Accepted  
**Date**: 2026-04-06

### Context

Multiple LLM providers needed (OpenAI, Anthropic, Groq, Ollama).

### Decision

- Abstract LlmProvider trait
- OpenAiProvider as primary implementation
- Configurable via environment
- Fallback provider support (TODO)
