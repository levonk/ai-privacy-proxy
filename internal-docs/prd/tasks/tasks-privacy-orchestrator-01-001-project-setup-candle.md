---
story_id: "01-001"
story_title: "Project Setup & Candle Integration"
story_name: "project-setup-candle"
prd_name: "privacy-orchestrator"
prd_file: "internal-docs/feature/privacy-orchestrator/prd-privacy-orchestrator.md"
phase: 1
parallel_id: 1
branch: "feature/current/privacy-orchestrator/story-01-001-project-setup-candle"
status: "todo"
assignee: ""
reviewer: ""
dependencies: []
parallel_safe: true
modules: ["core", "model-integration"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "foundation"]
due: "2024-07-20"
created_at: "2024-06-22"
updated_at: "2024-06-22"
---

## Summary

Initialize the Rust project with Candle (HuggingFace's Rust library) integration for PII detection. This story sets up the foundational project structure, dependencies, and model loading infrastructure that all other stories depend on.

## Sub-Tasks

- [ ] Initialize Rust project with Cargo — `Cargo.toml`, `src/main.rs`, `src/lib.rs`
- [ ] Add Candle dependencies (candle, candle-transformers, candle-nn) to `Cargo.toml`
- [ ] Add web framework dependency (decide between Actix-web and Axum)
- [ ] Add supporting dependencies (tokio, serde, serde_yaml, anyhow, tracing)
- [ ] Create project directory structure: `src/{core, model, detection, transformation, config, proxy, cli}`
- [ ] Implement model loading module in `src/model/loader.rs` — load OpenAI privacy-filter from HuggingFace
- [ ] Implement model configuration in `src/model/config.rs` — model path, device selection (CPU/GPU)
- [ ] Create basic model inference interface in `src/model/inference.rs` — run detection on text input
- [ ] Add error handling types in `src/core/error.rs` — custom error types for model operations
- [ ] Implement basic logging setup in `src/core/logging.rs` — structured logging with tracing
- [ ] Create health check stub in `src/core/health.rs` — basic health status endpoint
- [ ] Write unit tests for model loading in `src/model/loader.test.rs`
- [ ] Write integration tests for model inference in `src/model/inference.test.rs`
- [ ] Create example configuration file in `config/default.yaml` — basic model settings
- [ ] Add README with setup instructions and Candle integration notes
- [ ] Create Dockerfile stub for containerization

## Relevant Files

- `Cargo.toml` — Project dependencies and metadata
- `src/main.rs` — Application entry point
- `src/lib.rs` — Library exports
- `src/model/loader.rs` — Model loading logic
- `src/model/config.rs` — Model configuration structures
- `src/model/inference.rs` — Model inference interface
- `src/core/error.rs` — Custom error types
- `src/core/logging.rs` — Logging configuration
- `src/core/health.rs` — Health check implementation
- `config/default.yaml` — Default configuration
- `Dockerfile` — Container definition
- `README.md` — Project documentation

## Acceptance Criteria

- [ ] Rust project compiles successfully with `cargo build`
- [ ] Candle dependencies are correctly configured
- [ ] OpenAI privacy-filter model can be loaded from HuggingFace
- [ ] Model can run basic inference on text input
- [ ] Project structure follows Rust best practices
- [ ] All unit tests pass with `cargo test`
- [ ] Basic health check endpoint responds
- [ ] Docker container can be built successfully

## Test Plan

- Unit: `cargo test --lib`
- Integration: `cargo test --test integration`
- Build: `cargo build --release`
- Format: `cargo fmt --check`
- Clippy: `cargo clippy -- -D warnings`

## Observability

- Add structured logging for model loading events
- Add metrics for model loading time and memory usage
- Add health check status for model availability
- Log model inference latency

## Compliance

- Ensure model loading follows security best practices
- Validate model source from official HuggingFace repository
- No PII data logged during model operations
- Secure handling of model files and configuration

## Risks & Mitigations

- Risk: Model download failure — Mitigation: Implement fallback to local model cache
- Risk: Memory usage — Mitigation: Add memory monitoring and limits
- Risk: Candle API changes — Mitigation: Pin specific version in Cargo.toml
- Risk: Model loading latency — Mitigation: Implement lazy loading and caching

## Dependencies

- None (foundational story)

## Notes

- This story establishes the foundation for all subsequent stories
- Model loading should be efficient and support both CPU and GPU inference
- Error handling should be comprehensive for model operations
- Logging should provide visibility into model operations without exposing sensitive data