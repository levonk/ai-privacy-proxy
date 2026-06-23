---
story_id: "01-006"
story_title: "CLI Interface"
story_name: "cli-interface"
prd_name: "privacy-orchestrator"
prd_file: "internal-docs/feature/privacy-orchestrator/prd-privacy-orchestrator.md"
phase: 1
parallel_id: 6
branch: "feature/current/privacy-orchestrator/story-01-006-cli-interface"
status: "todo"
assignee: ""
reviewer: ""
dependencies: ["01-003", "01-004"]
parallel_safe: true
modules: ["cli"]
priority: "MUST"
risk_level: "medium"
tags: ["feat", "backend", "cli"]
due: "2024-07-20"
created_at: "2024-06-22"
updated_at: "2024-06-22"
---

## Summary

Implement command-line interface for interactive PII detection and transformation, enabling rapid testing, manual usage, and AI coding tool integration when HTTP proxy is not available. Supports multiple output formats including TOON for AI consumption.

## Sub-Tasks

- [x] Add CLI dependency to `Cargo.toml` — clap for argument parsing
- [x] Define CLI command structure in `src/cli/commands.rs` — detect, transform, analyze, config commands
- [x] Implement CLI argument parsing in `src/cli/args.rs` — parse command-line arguments
- [x] Create detect command in `src/cli/detect.rs` — detect PII in input text
- [x] Create transform command in `src/cli/transform.rs` — transform PII in input text
- [x] Create analyze command in `src/cli/analyze.rs` — analyze PII statistics
- [x] Create config command in `src/cli/config.rs` — manage configuration
- [x] Implement interactive mode in `src/cli/interactive.rs` — interactive REPL for testing
- [x] Add TOON format output in `src/cli/toon.rs` — output results in TOON format for AI
- [x] Implement JSON output in `src/cli/json.rs` — output results in JSON format
- [x] Add pretty-print output in `src/cli/pretty.rs` — human-readable output
- [x] Implement file input/output in `src/cli/files.rs` — read from/write to files
- [x] Add CLI error handling in `src/cli/error.rs` — CLI-specific error messages
- [x] Write unit tests for CLI commands in `src/cli/*.test.rs`
- [x] Create CLI usage documentation in `docs/cli.md`
- [x] Add CLI examples in `examples/cli/`

## Relevant Files

- `src/cli/commands.rs` — CLI command definitions
- `src/cli/args.rs` — Argument parsing
- `src/cli/detect.rs` — Detect command
- `src/cli/transform.rs` — Transform command
- `src/cli/analyze.rs` — Analyze command
- `src/cli/config.rs` — Config command
- `src/cli/interactive.rs` — Interactive mode
- `src/cli/toon.rs` — TOON format output
- `src/cli/json.rs` — JSON format output
- `src/cli/pretty.rs` — Pretty-print output
- `src/cli/files.rs` — File I/O
- `src/cli/error.rs` — CLI error handling
- `docs/cli.md` — CLI documentation
- `examples/cli/*` — CLI usage examples

## Acceptance Criteria

- [x] CLI can detect PII from command-line input
- [x] CLI can transform PII from command-line input
- [x] CLI can analyze PII statistics
- [x] CLI can manage configuration
- [x] Interactive mode provides REPL for testing
- [x] TOON format output works for AI consumption
- [x] JSON format output works for programmatic use
- [x] Pretty-print output is human-readable
- [x] File input/output works correctly
- [x] CLI provides helpful error messages
- [x] All unit tests pass
- [x] CLI documentation is comprehensive

## Test Plan

- Unit: `cargo test --lib cli`
- Integration: `cargo test --test cli_integration`
- Manual: Test CLI commands manually
- Format: `cargo fmt --check`
- Clippy: `cargo clippy -- -D warnings`

## Observability

- Log CLI command execution
- Track CLI usage statistics
- Monitor CLI performance
- Add CLI metrics to `/metrics` endpoint (when proxy is running)
- Log CLI errors and warnings

## Compliance

- Ensure CLI doesn't log sensitive input data
- Validate file paths to prevent directory traversal
- Implement secure handling of configuration files
- No PII in CLI output unless explicitly requested

## Risks & Mitigations

- Risk: CLI complexity — Mitigation: Provide clear help text and examples
- Risk: TOON format changes — Mitigation: Pin TOON library version
- Risk: File I/O errors — Mitigation: Comprehensive error handling and validation
- Risk: Interactive mode security — Mitigation: Clear session boundaries and cleanup

## Dependencies

- 01-003 (Transformation Engine)
- 01-004 (Configuration Management)

## Notes

- CLI enables rapid testing and development without HTTP proxy
- TOON format is critical for AI coding tool integration
- Interactive mode provides immediate feedback for testing
- Multiple output formats support different use cases
- CLI should be intuitive and well-documented