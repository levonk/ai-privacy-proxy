# AI Privacy Proxy

Privacy Orchestrator - Multi-stage PII detection and transformation service with Rust proxy and Next.js management UI.

## Overview

AI Privacy Proxy is a comprehensive privacy protection service that provides intelligent PII (Personally Identifiable Information) detection and transformation using OpenAI's privacy-filter model. The service acts as a proxy in AI analytics pipelines, detecting PII in requests and applying configurable transformation rules before data reaches downstream services.

## Architecture

This is an Nx monorepo containing:

- **apps/proxy**: Rust-based core service with CLI and HTTP proxy capabilities
- **apps/web**: Next.js management UI for configuration and analytics

## Technology Stack

### Rust Proxy Service
- **Language**: Rust
- **ML Framework**: Candle (HuggingFace's Rust library)
- **Model**: OpenAI privacy-filter from HuggingFace
- **Web Framework**: Axum
- **CLI**: Clap

### Next.js Web Interface
- **Framework**: Next.js 14
- **Language**: TypeScript
- **Styling**: Tailwind CSS
- **UI Components**: Radix UI

## Development

### Prerequisites
- Node.js 18+
- pnpm 8+
- Rust stable toolchain
- Devbox (optional but recommended)

### Setup

```bash
# Install dependencies
pnpm install

# Run development servers
pnpm dev

# Build all projects
pnpm build

# Run tests
pnpm test

# Lint all projects
pnpm lint
```

### Rust Proxy Development

```bash
# Run proxy server
cd apps/proxy
cargo run -- proxy

# Run CLI tool
cargo run -- cli

# Build
cargo build --release

# Test
cargo test

# Lint
cargo clippy -- -D warnings

# Format
cargo fmt
```

### ML Model Setup

The project uses Candle (HuggingFace's Rust library) for ML model integration. Currently, the model integration is implemented as stubs pending model architecture decisions.

**Current Status:**
- Project structure with model loading, configuration, and inference interfaces
- Core error handling, logging, and health check infrastructure
- Unit tests for model components
- Configuration management with YAML support

**Future Implementation:**
- Actual Candle model loading and inference when model architecture is finalized
- HuggingFace model download integration
- GPU/CUDA support when hardware requirements are determined

**Model Configuration:**
Edit `apps/proxy/config/default.yaml` to configure model settings:
- `model_path`: Path to the model directory
- `repo_id`: HuggingFace repository ID
- `max_seq_length`: Maximum sequence length for the model
- `batch_size`: Batch size for inference

### Next.js Web Development

```bash
# Run dev server
cd apps/web
npm run dev

# Build
npm run build

# Start production server
npm run start

# Lint
npm run lint

# Type check
npm run typecheck
```

## License

This project is dual-licensed:

- **AGPL-3.0** for open-source use
- **Commercial License** for enterprise use

See [LICENSE.md](LICENSE.md) for details.

## Contributing

By contributing to this project, you agree to the dual licensing agreement. See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## Documentation

- [PRD](internal-docs/feature/prd-privacy-orchestrator.md) - Product Requirements Document
- [Task Index](internal-docs/feature/tasks/index-privacy-orchestrator.md) - Implementation tasks
- [License](LICENSE.md) - Dual licensing information
- [Contributing](CONTRIBUTING.md) - Contribution guidelines