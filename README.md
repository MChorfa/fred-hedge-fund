# Fred Hedge Fund

[![CKODEX](https://img.shields.io/badge/CKODEX-Compliant-blue)](https://ckodex.dev)
[![SLSA](https://img.shields.io/badge/SLSA-L4-green)](https://slsa.dev)
[![Rust](https://img.shields.io/badge/Rust-1.80+-orange)](https://rust-lang.org)

AI-powered hedge fund system built with Rust, featuring strict CKODEX compliance, evidence-native engineering, and SLSA L4 supply chain security.

This is a **hard-fork** and complete rewrite of the original Python-based ai-hedge-fund, migrated to Rust with enterprise-grade security, observability, and compliance features.

## Architecture

Built on **Clean Architecture** + **Hexagonal Architecture** (Ports & Adapters) with three spaces:

- **Kernel Space**: Core domain logic, state machines, invariants
- **Validation Space**: Policies, governance, orchestration
- **Presentation Space**: APIs, UIs, CLIs
- **Proof Space**: Evidence, attestations, audit, compliance (cross-cutting)

## Agents

The system employs 19 specialized agents:

**Value Investors:**
- Warren Buffett - Wonderful companies at fair prices
- Ben Graham - Margin of safety
- Charlie Munger - High-quality businesses

**Growth Investors:**
- Cathie Wood - Innovation and disruption
- Phil Fisher - Scuttlebutt research
- Peter Lynch - Ten-baggers in everyday businesses

**Contrarians & Macro:**
- Michael Burry - Deep value contrarian
- Nassim Taleb - Tail risk and antifragility
- Stanley Druckenmiller - Macro asymmetric opportunities

**Specialists:**
- Aswath Damodaran - Disciplined valuation
- Bill Ackman - Activist investing
- Mohnish Pabrai - Dhandho investing
- Rakesh Jhunjhunwala - Indian markets

**System Agents:**
- Valuation Agent - Intrinsic value calculation
- Sentiment Agent - Market sentiment analysis
- Fundamentals Agent - Fundamental analysis
- Technicals Agent - Technical indicators
- Risk Manager - Risk metrics and position limits
- Portfolio Manager - Final trading decisions

## CKODEX Compliance

This project follows strict CKODEX principles:

- **Evidence-Native Engineering**: All operations produce verifiable evidence (SBOMs, attestations, provenance)
- **SLSA L4 Supply Chain**: Build verification, hermetic builds, signed attestations
- **Zero Trust**: mTLS everywhere, workload identity via SPIFFE/SPIRE
- **Security by Design**: Threat-modeled, defense in depth
- **Supply Chain Security**: in-toto attestations, cosign signatures, SBOM generation

## Quick Start

```bash
# Clone the repository
git clone https://github.com/MChorfa/fred-hedge-fund.git
cd fred-hedge-fund

# Build the project
cargo build --release

# Run with configuration
export OPENAI_API_KEY=your-key
export FINANCIAL_DATA_API_KEY=your-key
./target/release/fred-cli --tickers AAPL,MSFT,NVDA
```

## Development

### Prerequisites
- Rust 1.80+
- Docker (for Dagger CI/CD)
- Buf CLI (for protobuf)
- GitHub CLI (optional)

### Workspace Structure
```
crates/
├── fred-domain/        # Core domain logic, pure Rust
├── fred-application/   # Use cases, orchestration
├── fred-infrastructure/ # External adapters
├── fred-interface/     # CLI, API, config
└── fred-agents/        # Trading agent implementations
```

### Building
```bash
# Build all crates
cargo build

# Build optimized release
cargo build --release

# Run tests
cargo test

# Generate documentation
cargo doc --open
```

## CI/CD

Uses Dagger for portable, reproducible pipelines:

```bash
# Run CI locally
dagger call

# Build with SLSA provenance
dagger call -m ci build --source=. --provenance=true

# Generate SBOM
dagger call -m ci sbom --source=.
```

## Security

- All dependencies pinned with checksum verification
- SBOM generated at build time (Syft/CycloneDX)
- Attestations via in-toto and SLSA provenance
- Signatures via Sigstore/cosign
- No secrets in code - use Vault or environment variables

## Disclaimer

**This project is for educational and research purposes only.**

- Not intended for real trading or investment
- No investment advice or guarantees provided
- Creator assumes no liability for financial losses
- Consult a financial advisor for investment decisions
- Past performance does not indicate future results

## License

MIT License - see [LICENSE](LICENSE) for details.

## Evidence & Compliance

- Build attestations: `.attestations/`
- SBOMs: `.sbom/`
- SLSA provenance: `.provenance/`
- Security documentation: `docs/security/`
