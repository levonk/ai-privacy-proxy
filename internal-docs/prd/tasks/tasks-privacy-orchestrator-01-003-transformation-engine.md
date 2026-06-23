---
story_id: "01-003"
story_title: "Transformation Engine"
story_name: "transformation-engine"
prd_name: "privacy-orchestrator"
prd_file: "internal-docs/feature/privacy-orchestrator/prd-privacy-orchestrator.md"
phase: 1
parallel_id: 3
branch: "feature/current/privacy-orchestrator/story-01-003-transformation-engine"
status: "in-progress"
assignee: ""
reviewer: ""
dependencies: ["01-002"]
parallel_safe: true
modules: ["transformation-engine"]
priority: "MUST"
risk_level: "high"
tags: ["feat", "backend", "core"]
due: "2024-07-20"
created_at: "2024-06-22"
updated_at: "2024-06-22"
---

## Summary

Implement the transformation engine that applies configurable PII transformation modes based on detection results. This engine supports multiple transformation strategies including hash substitution, redaction, masking, and date perturbation.

## Sub-Tasks

- [x] Define transformation mode enum in `src/transformation/modes.rs` — LeaveAlone, HashSubstitution, RedactSameLength, RedactFixedLength, MaskFirstLast, DatePerturbation, CustomPattern
- [x] Create transformation configuration in `src/transformation/config.rs` — per-PII-type mode settings, parameters
- [x] Implement hash substitution in `src/transformation/hash.rs` — generate hash-based placeholders
- [x] Implement redaction (same length) in `src/transformation/redact_same.rs` — asterisk replacement preserving length
- [x] Implement redaction (fixed length) in `src/transformation/redact_fixed.rs` — fixed-length asterisk replacement
- [x] Implement masking (first/last) in `src/transformation/mask.rs` — show first and last characters
- [x] Implement date perturbation in `src/transformation/date_perturb.rs` — preserve year, randomize month/day
- [x] Implement custom pattern replacement in `src/transformation/custom.rs` — regex-based transformations
- [x] Build transformation engine in `src/transformation/engine.rs` — coordinate transformations based on configuration
- [x] Implement text manipulation in `src/transformation/text_manip.rs` — apply transformations using byte offsets
- [x] Add transformation validation in `src/transformation/validation.rs` — ensure transformations are safe and reversible
- [x] Create transformation statistics in `src/transformation/stats.rs` — track transformation metrics
- [x] Write unit tests for each transformation mode in `src/transformation/*.test.rs`
- [x] Write integration tests for transformation engine in `src/transformation/engine.test.rs`
- [x] Create test fixtures for transformation scenarios in `tests/fixtures/transformation_samples.json`

## Relevant Files

- `src/transformation/modes.rs` — Transformation mode definitions
- `src/transformation/config.rs` — Transformation configuration
- `src/transformation/hash.rs` — Hash substitution implementation
- `src/transformation/redact_same.rs` — Same-length redaction
- `src/transformation/redact_fixed.rs` — Fixed-length redaction
- `src/transformation/mask.rs` — First/last character masking
- `src/transformation/date_perturb.rs` — Date perturbation
- `src/transformation/custom.rs` — Custom pattern replacement
- `src/transformation/engine.rs` — Main transformation engine
- `src/transformation/text_manip.rs` — Text manipulation utilities
- `src/transformation/validation.rs` — Transformation validation
- `src/transformation/stats.rs` — Transformation statistics
- `tests/fixtures/transformation_samples.json` — Test data

## Acceptance Criteria

- [x] All 7 transformation modes work correctly
- [x] Transformations preserve text structure and formatting
- [x] Hash substitutions are deterministic and reversible
- [x] Date perturbation preserves year accuracy
- [x] Redaction and masking produce expected output formats
- [x] Custom patterns support regex replacement
- [x] Transformations handle overlapping PII entities correctly
- [x] Transformation engine respects per-PII-type configuration
- [x] All unit tests pass
- [x] Integration tests demonstrate end-to-end transformation

## Test Plan

- Unit: `cargo test --lib transformation`
- Integration: `cargo test --test transformation_integration`
- Format: `cargo fmt --check`
- Clippy: `cargo clippy -- -D warnings`

## Observability

- Log transformation events (mode applied, entities transformed)
- Track transformation latency metrics
- Monitor transformation statistics by PII type
- Add transformation metrics to `/metrics` endpoint
- Log transformation validation failures

## Compliance

- Ensure transformations don't leak PII in logs
- Validate that hash substitutions are cryptographically secure
- Ensure date perturbation doesn't preserve exact dates
- Implement secure handling of transformation parameters

## Risks & Mitigations

- Risk: Transformations break text structure — Mitigation: Implement validation and rollback
- Risk: Hash collisions — Mitigation: Use strong hash algorithm with sufficient length
- Risk: Date perturbation not random enough — Mitigation: Use cryptographically secure random
- Risk: Custom patterns introduce security vulnerabilities — Mitigation: Validate and sanitize patterns

## Dependencies

- 01-002 (PII Detection Engine)

## Notes

- Transformation engine is critical for privacy protection
- Each transformation mode must be thoroughly tested
- Text manipulation must handle UTF-8 correctly
- Transformation configuration should be flexible and extensible
- Consider performance impact of complex transformations