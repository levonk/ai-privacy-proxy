---
story_id: "02-004"
story_title: "TOON Format Integration"
story_name: "toon-format"
prd_name: "privacy-orchestrator"
prd_file: "internal-docs/feature/privacy-orchestrator/prd-privacy-orchestrator.md"
phase: 2
parallel_id: 4
branch: "feature/current/privacy-orchestrator/story-02-004-toon-format"
status: "done"
assignee: ""
reviewer: ""
dependencies: ["01-003"]
parallel_safe: true
modules: ["output-formats"]
priority: "SHOULD"
risk_level: "low"
tags: ["feat", "backend", "format"]
due: "2024-07-27"
created_at: "2024-06-22"
updated_at: "2024-06-22"
---

## Summary

Integrate TOON (Token-Oriented Object Notation) format support for AI-optimized output. TOON provides ~40% token savings compared to JSON while maintaining the same data model, making it ideal for AI coding tool integration.

## Sub-Tasks

- [x] Add TOON library dependency to `Cargo.toml` — Rust TOON implementation
- [x] Define TOON output structures in `src/toon/types.rs` — TOON-compatible data structures
- [x] Implement TOON serialization in `src/toon/serialize.rs` — convert results to TOON format
- [x] Create TOON output formatter in `src/toon/formatter.rs` — format PII detection results in TOON
- [x] Add TOON configuration in `src/toon/config.rs` — configure TOON output options
- [x] Implement TOON validation in `src/toon/validation.rs` — validate TOON output
- [x] Create TOON CLI output in `src/cli/toon.rs` — integrate TOON with CLI commands
- [x] Add TOON HTTP endpoint in `src/proxy/toon.rs` — optional TOON format endpoint
- [x] Write unit tests for TOON serialization in `src/toon/*.test.rs`
- [x] Write integration tests for TOON output in `src/toon/integration.test.rs`
- [x] Create TOON output examples in `examples/toon/`
- [x] Add TOON format documentation in `docs/toon_format.md`

## Relevant Files

- `src/toon/types.rs` — TOON type definitions
- `src/toon/serialize.rs` — TOON serialization
- `src/toon/formatter.rs` — TOON output formatting
- `src/toon/config.rs` — TOON configuration
- `src/toon/validation.rs` — TOON validation
- `src/cli/toon.rs` — CLI TOON output (update existing)
- `src/proxy/toon.rs` — HTTP TOON endpoint
- `examples/toon/*` — TOON output examples
- `docs/toon_format.md` — TOON format documentation

## Acceptance Criteria

- [x] PII detection results can be serialized to TOON format
- [x] TOON output is valid per TOON specification
- [x] CLI can output results in TOON format
- [x] HTTP endpoint can return TOON format (optional)
- [x] TOON output maintains all detection information
- [x] TOON serialization is efficient and fast
- [x] All unit tests pass
- [x] Integration tests demonstrate TOON functionality

## Test Plan

- Unit: `cargo test --lib toon`
- Integration: `cargo test --test toon_integration`
- Manual: Test CLI TOON output
- Validation: Validate TOON output against specification
- Format: `cargo fmt --check`
- Clippy: `cargo clippy -- -D warnings`

## Observability

- Log TOON serialization events
- Track TOON output usage statistics
- Monitor TOON serialization performance
- Add TOON metrics to `/metrics` endpoint
- Log TOON validation failures

## Compliance

- Ensure TOON output doesn't expose sensitive information
- Validate TOON format for correctness
- Implement secure handling of TOON configuration
- No PII in TOON output logs

## Risks & Mitigations

- Risk: TOON library changes — Mitigation: Pin specific version in Cargo.toml
- Risk: TOON format incompatibility — Mitigation: Comprehensive validation and testing
- Risk: Performance impact — Mitigation: Optimization and benchmarking
- Risk: TOON specification changes — Mitigation: Monitor for updates and test compatibility

## Dependencies

- 01-003 (Transformation Engine)

## Notes

- TOON format provides significant token savings for AI consumption
- TOON is ideal for AI coding tool integration
- TOON maintains the same data model as JSON with better efficiency
- TOON output should be validated against specification
- Documentation should explain TOON benefits and usage