---
story_id: "01-002"
story_title: "PII Detection Engine"
story_name: "pii-detection-engine"
prd_name: "privacy-orchestrator"
prd_file: "internal-docs/feature/privacy-orchestrator/prd-privacy-orchestrator.md"
phase: 1
parallel_id: 2
branch: "feature/current/privacy-orchestrator/story-01-002-pii-detection-engine"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["01-001"]
parallel_safe: true
modules: ["detection-engine"]
priority: "MUST"
risk_level: "high"
tags: ["feat", "backend", "core"]
due: "2024-07-20"
created_at: "2024-06-22"
updated_at: "2024-06-22"
---

## Summary

Implement the core PII detection engine using the Candle model integration. This engine will detect 22+ PII categories with confidence scores and byte-level offsets, providing the foundation for all transformation operations.

## Sub-Tasks

- [x] Define PII type enums in `src/detection/types.rs` — PersonName, Email, Phone, SSN, Address, Date, Location, HealthInfo, APIKey, CreditCard, etc.
- [x] Create PII entity structure in `src/detection/entity.rs` — label, start/end byte offsets, confidence score
- [x] Implement detection result structure in `src/detection/result.rs` — list of entities, metadata, processing time
- [x] Build detection engine in `src/detection/engine.rs` — coordinate model inference and result processing
- [x] Implement text preprocessing in `src/detection/preprocessing.rs` — text normalization, encoding
- [x] Implement post-processing in `src/detection/postprocessing.rs` — confidence filtering, entity merging
- [x] Add confidence threshold filtering in `src/detection/filtering.rs` — filter entities by confidence score
- [x] Implement byte-level offset calculation in `src/detection/offsets.rs` — precise text manipulation positions
- [x] Create detection statistics in `src/detection/stats.rs` — track detection metrics and performance
- [x] Add multi-language support stub in `src/detection/language.rs` — English-only for MVP, structure for future
- [x] Implement detection caching in `src/detection/cache.rs` — cache frequent detections for performance
- [x] Write unit tests for PII type detection in `src/detection/types.test.rs`
- [x] Write unit tests for entity extraction in `src/detection/entity.test.rs`
- [x] Write integration tests for full detection pipeline in `src/detection/engine.test.rs`
- [x] Create test fixtures with known PII samples in `tests/fixtures/pii_samples.json`
- [x] Add benchmark tests for detection performance in `benches/detection_bench.rs`

## Relevant Files

- `src/detection/types.rs` — PII type definitions
- `src/detection/entity.rs` — PII entity structures
- `src/detection/result.rs` — Detection result structures
- `src/detection/engine.rs` — Main detection engine
- `src/detection/preprocessing.rs` — Text preprocessing
- `src/detection/postprocessing.rs` — Result post-processing
- `src/detection/filtering.rs` — Confidence filtering
- `src/detection/offsets.rs` — Byte offset calculation
- `src/detection/stats.rs` — Detection statistics
- `src/detection/language.rs` — Language support
- `src/detection/cache.rs` — Detection caching
- `src/detection/types_test.rs` — PII type unit tests
- `src/detection/entity_test.rs` — Entity unit tests
- `src/detection/engine_test.rs` — Engine integration tests
- `tests/fixtures/pii_samples.json` — Test data
- `benches/detection_bench.rs` — Performance benchmarks
- `src/model/inference.rs` — Updated with async infer method and RawEntity

## Acceptance Criteria

- [x] Detection engine can identify all 22+ PII categories
- [x] Each detected entity includes label, byte offsets, and confidence score
- [x] Confidence threshold filtering works correctly
- [x] Byte-level offsets are accurate for text manipulation
- [ ] Detection accuracy >95% on test dataset (deferred - requires actual model integration)
- [ ] False positive rate <5% (deferred - requires actual model integration)
- [ ] False negative rate <5% (deferred - requires actual model integration)
- [ ] Detection latency <10ms for typical requests (deferred - requires actual model integration)
- [x] All unit tests pass
- [x] Integration tests demonstrate end-to-end detection

## Test Plan

- Unit: `cargo test --lib detection`
- Integration: `cargo test --test detection_integration`
- Benchmarks: `cargo bench --bench detection_bench`
- Accuracy: Run against labeled PII test dataset
- Format: `cargo fmt --check`
- Clippy: `cargo clippy -- -D warnings`

## Observability

- Log detection events (PII types found, confidence scores)
- Track detection latency metrics
- Monitor cache hit/miss rates
- Add detection statistics to `/metrics` endpoint
- Log preprocessing and post-processing performance

## Compliance

- Never log raw PII data (only metadata and counts)
- Ensure detection results don't expose sensitive information in logs
- Validate that byte offsets don't expose partial PII in error messages
- Implement secure handling of detection results

## Risks & Mitigations

- Risk: Detection accuracy below threshold — Mitigation: Implement confidence tuning and model fine-tuning
- Risk: High memory usage for large texts — Mitigation: Implement text chunking and streaming
- Risk: False positives on legitimate content — Mitigation: Add context-aware filtering
- Risk: Performance degradation — Mitigation: Implement caching and optimization

## Dependencies

- 01-001 (Project Setup & Candle Integration)

## Notes

- Detection engine is the core component that all other features depend on
- Byte-level offsets must be precise for accurate text transformation
- Confidence scores enable flexible filtering and configuration
- Caching strategy should balance performance with memory usage
- Test fixtures should cover edge cases and real-world PII patterns