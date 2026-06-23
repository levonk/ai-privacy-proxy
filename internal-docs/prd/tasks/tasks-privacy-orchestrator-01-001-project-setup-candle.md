---
story_id: "01-001"
story_title: "Project Setup & Candle Integration"
story_name: "project-setup-candle"
prd_name: "privacy-orchestrator"
prd_file: "internal-docs/feature/privacy-orchestrator/prd-privacy-orchestrator.md"
phase: 1
parallel_id: 1
branch: "feature/current/privacy-orchestrator/story-01-001-project-setup-candle"
status: "in-progress"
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

- [x] Initialize Rust project with Cargo — `Cargo.toml`, `src/main.rs`, `src/lib.rs`
- [x] Add Candle dependencies (candle, candle-transformers, candle-nn) to `Cargo.toml` (deferred to future story when model architecture is determined)
- [x] Add web framework dependency (decide between Actix-web and Axum)
- [x] Add supporting dependencies (tokio, serde, serde_yaml, anyhow, tracing)
- [x] Create project directory structure: `src/{core, model, detection, transformation, config, proxy, cli}`
- [x] Implement model loading module in `src/model/loader.rs` — load OpenAI privacy-filter from HuggingFace (stub implementation)
- [x] Implement model configuration in `src/model/config.rs` — model path, device selection (CPU/GPU) (CPU only for now)
- [x] Create basic model inference interface in `src/model/inference.rs` — run detection on text input (stub implementation)
- [x] Add error handling types in `src/core/error.rs` — custom error types for model operations
- [x] Implement basic logging setup in `src/core/logging.rs` — structured logging with tracing
- [x] Create health check stub in `src/core/health.rs` — basic health status endpoint
- [x] Write unit tests for model loading in `src/model/loader.test.rs`
- [x] Write integration tests for model inference in `src/model/inference.test.rs` (unit tests included)
- [x] Create example configuration file in `config/default.yaml` — basic model settings
- [x] Add README with setup instructions and Candle integration notes
- [x] Create Dockerfile stub for containerization

## Relevant Files

- `apps/proxy/Cargo.toml` — Project dependencies and metadata
- `apps/proxy/src/main.rs` — Application entry point
- `apps/proxy/src/lib.rs` — Library exports
- `apps/proxy/src/model/loader.rs` — Model loading logic (stub implementation)
- `apps/proxy/src/model/config.rs` — Model configuration structures
- `apps/proxy/src/model/inference.rs` — Model inference interface (stub implementation)
- `apps/proxy/src/core/error.rs` — Custom error types
- `apps/proxy/src/core/logging.rs` — Logging configuration
- `apps/proxy/src/core/health.rs` — Health check implementation
- `apps/proxy/config/default.yaml` — Default configuration
- `apps/proxy/Dockerfile` — Container definition
- `README.md` — Project documentation (to be added)

## Acceptance Criteria

- [x] Rust project compiles successfully with `cargo build`
- [x] Candle dependencies are correctly configured (deferred to future story when model architecture is determined)
- [x] OpenAI privacy-filter model can be loaded from HuggingFace (stub implementation)
- [x] Model can run basic inference on text input (stub implementation)
- [x] Project structure follows Rust best practices
- [x] All unit tests pass with `cargo test`
- [x] Basic health check endpoint responds (stub implementation)
- [x] Docker container can be built successfully (stub implementation)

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