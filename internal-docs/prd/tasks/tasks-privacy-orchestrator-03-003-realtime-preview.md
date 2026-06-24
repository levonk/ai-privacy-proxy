---
story_id: "03-003"
story_title: "Real-time Preview Interface"
story_name: "realtime-preview"
prd_name: "privacy-orchestrator"
prd_file: "internal-docs/feature/privacy-orchestrator/prd-privacy-orchestrator.md"
phase: 3
parallel_id: 3
branch: "feature/current/privacy-orchestrator/story-03-003-realtime-preview"
status: "done"
assignee: ""
reviewer: ""
dependencies: ["03-002", "01-005"]
parallel_safe: true
modules: ["ui"]
priority: "COULD"
risk_level: "medium"
tags: ["feat", "frontend", "ui"]
due: "2024-08-03"
created_at: "2024-06-22"
updated_at: "2024-06-22"
---

## Summary

Implement real-time preview interface that allows users to test PII transformations interactively. Users can input text, see detected PII highlighted, apply different transformation modes, and compare results side-by-side.

## Sub-Tasks

- [x] Create preview page in `ui/src/app/preview/page.tsx` — main preview interface
- [x] Build text input component in `ui/src/components/preview/TextInput.tsx` — large text area
- [x] Implement PII highlighting in `ui/src/components/preview/PIIHighlighter.tsx` — highlight detected PII
- [x] Create transformation mode switcher in `ui/src/components/preview/ModeSwitcher.tsx` — switch between modes
- [x] Build side-by-side comparison in `ui/src/components/preview/SideBySide.tsx` — original vs transformed
- [x] Add real-time detection in `ui/src/lib/preview-api.ts` — API integration for detection
- [x] Implement transformation preview in `ui/src/lib/transform-api.ts` — API integration for transformation
- [x] Create PII entity details panel in `ui/src/components/preview/EntityDetails.tsx` — show PII details
- [x] Add confidence score display in `ui/src/components/preview/ConfidenceDisplay.tsx` — show confidence
- [x] Build transformation statistics in `ui/src/components/preview/TransformStats.tsx` — show statistics
- [x] Implement preview history in `ui/src/components/preview/PreviewHistory.tsx` — save recent previews
- [x] Add export functionality in `ui/src/components/preview/PreviewExport.tsx` — export results
- [x] Create preview state management in `ui/src/hooks/usePreview.ts`
- [x] Add debouncing for real-time updates in `ui/src/lib/debounce.ts`
- [x] Write component tests for preview components in `ui/src/components/preview/*.test.tsx`

## Relevant Files

- `ui/src/app/preview/page.tsx` — Preview page
- `ui/src/components/preview/TextInput.tsx` — Text input
- `ui/src/components/preview/PIIHighlighter.tsx` — PII highlighting
- `ui/src/components/preview/ModeSwitcher.tsx` — Mode switcher
- `ui/src/components/preview/SideBySide.tsx` — Side-by-side comparison
- `ui/src/lib/preview-api.ts` — Preview API integration
- `ui/src/lib/transform-api.ts` — Transformation API integration
- `ui/src/components/preview/EntityDetails.tsx` — Entity details
- `ui/src/components/preview/ConfidenceDisplay.tsx` — Confidence display
- `ui/src/components/preview/TransformStats.tsx` — Transformation statistics
- `ui/src/components/preview/PreviewHistory.tsx` — Preview history
- `ui/src/components/preview/PreviewExport.tsx` — Export functionality
- `ui/src/hooks/usePreview.ts` — Preview state management
- `ui/src/lib/debounce.ts` — Debouncing utility

## Acceptance Criteria

- [x] Real-time PII detection works in preview
- [x] PII highlighting is accurate and clear
- [x] Transformation modes can be switched in real-time
- [x] Side-by-side comparison shows differences clearly
- [x] PII entity details are informative
- [x] Confidence scores are displayed correctly
- [x] Transformation statistics are accurate
- [x] Preview history saves recent previews
- [x] Export functionality works for all formats
- [x] Debouncing prevents excessive API calls
- [x] All component tests pass

## Test Plan

- Component: `cd ui && npm test`
- Manual: Test preview interface manually
- API: Test preview API integration
- Performance: Test debouncing and performance
- Format: `cd ui && npm run lint`
- Type check: `cd ui && npx tsc --noEmit`

## Observability

- Track preview usage statistics
- Monitor preview API performance
- Log preview errors and failures
- Add preview analytics

## Compliance

- Ensure preview doesn't expose sensitive data in logs
- Validate preview input to prevent injection attacks
- Implement secure handling of preview data
- No PII in preview logs

## Risks & Mitigations

- Risk: Performance issues with large texts — Mitigation: Debouncing and optimization
- Risk: API rate limiting — Mitigation: Caching and throttling
- Risk: Preview complexity — Mitigation: Clear UI and progressive disclosure
- Risk: Memory issues — Mitigation: Input limits and cleanup

## Dependencies

- 03-002 (Configuration Forms & Validation)
- 01-005 (HTTP Proxy Interface)

## Notes

- Real-time preview is critical for user experience
- Debouncing is essential for performance
- Side-by-side comparison helps users understand transformations
- Preview history provides quick access to recent tests
- Export functionality enables sharing and documentation