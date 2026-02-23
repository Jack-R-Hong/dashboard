---
stepsCompleted: ['step-01-detect-mode', 'step-02-load-context', 'step-03-risk-and-testability', 'step-04-coverage-plan', 'step-05-generate-output']
lastStep: 'step-05-generate-output'
lastSaved: '2026-02-23'
inputDocuments:
  - '_bmad/docs/prd.md'
  - '_bmad/docs/architecture.md'
  - '_bmad/docs/epics.md'
  - '_bmad/tea/testarch/knowledge/risk-governance.md'
  - '_bmad/tea/testarch/knowledge/test-levels-framework.md'
  - '_bmad/tea/testarch/knowledge/test-quality.md'
  - '_bmad/tea/testarch/knowledge/adr-quality-readiness-checklist.md'
---

# Test Design Progress — ZeroClaw WebPush Dashboard

## Step 1: Mode Detection & Prerequisites

**Mode Selected**: System-Level (Phase 3)
**Detection Method**: File-based (no sprint-status.yaml) + artifact analysis

### Artifacts Found
- **PRD**: `_bmad/docs/prd.md` (983 lines, 74 FRs, complete)
- **Architecture**: `_bmad/docs/architecture.md` (1032 lines, complete)
- **Epics**: `_bmad/docs/epics.md` (6 epics, 38 stories, complete)

### Prerequisites — All Met
- [x] PRD with functional + non-functional requirements
- [x] ADR / architecture decision records
- [x] Architecture / tech-spec document

### Project Summary
- **Project**: ZeroClaw WebPush Dashboard
- **Stack**: Full-Rust (Dioxus 0.7.3 WASM + Axum backend)
- **Domain**: Security-first, self-hosted push notification dashboard
- **Encryption**: Dual-layer (WebPush RFC 8291 + XChaCha20-Poly1305 E2E)
- **Scale**: Single-user, personal use
- **Complexity**: Medium-High (security-driven)

## Step 2: Context & Knowledge Base

### Configuration
- `tea_use_playwright_utils`: true
- `tea_browser_automation`: auto
- `test_stack_type`: auto → detected **fullstack** (Rust: Dioxus WASM + Axum)
- `test_artifacts`: `_bmad-output/test-artifacts`

### Stack Detection
- `Cargo.toml` found with `dioxus` (fullstack + router), `axum`, `web-sys`, `wasm-bindgen`
- No `package.json` (project level), no `playwright.config.*`
- Detected stack: **fullstack** (Rust — WASM frontend + native backend)

### Knowledge Fragments Loaded
| Fragment | Tier | Purpose |
|----------|------|---------|
| risk-governance.md | Core | Scoring matrix, gate decisions |
| test-levels-framework.md | Core | Unit/integration/E2E selection |
| test-quality.md | Core | Deterministic, isolated, explicit tests |
| adr-quality-readiness-checklist.md | Extended | 8-category, 29-criteria NFR assessment |

### Extracted Integration Points
1. ZeroClaw Channel trait (external framework integration)
2. web-push-core library (local workspace `../web-push`)
3. Browser Push Services (FCM, Mozilla Push, WNS, APNS)
4. Service Worker JS bridge (sw.js → postMessage → WASM)
5. SQLCipher database (encrypted at rest)

### Extracted NFRs
- **Performance**: <5s E2E latency, <2s initial load, <100ms WASM decrypt, <50ms DB query
- **Reliability**: ≥99% push delivery, WAL mode, graceful degradation
- **Security**: Dual-layer encryption, zeroize, constant-time comparison, input validation
- **Portability**: Chrome/Firefox/Edge/Safari, Linux/macOS

### Existing Test Coverage
- **No existing tests** (greenfield project)
- Architecture defines test locations: `tests/` (integration), `tests/wasm/` (WASM), `tests/e2e/` (E2E)
- Test naming convention defined: `test_{module}_{scenario}_{expected_outcome}`

## Step 3: Testability & Risk Assessment

### Testability Concerns
1. No test infrastructure (greenfield — no framework setup yet)
2. Service Worker testing gap (separate JS context, no clear mock strategy)
3. Zeroize verification challenge (WASM memory model differs from native)
4. Push service mocking (no HTTP mock strategy for FCM/Mozilla responses)
5. Cross-target testing (crypto module must work identically on WASM + native)
6. No seeding APIs for test data injection

### Testability Strengths
1. Clean trait boundaries (ZeroClaw Channel trait is mockable)
2. Structured error types (thiserror-based, precise error testing)
3. Well-defined API surface (8 REST endpoints)
4. Pure crypto functions (side-effect-free, highly testable)
5. SQLite in-memory support (fast, isolated DB tests)
6. Clear component boundaries (components/, server/, crypto/, hooks/)

### ASRs Identified
- ACTIONABLE: Dual-layer encryption, SW security boundary, Zeroize in WASM, Cross-target crypto, Push service mocking, Browser subscription lifecycle
- FYI: SQLCipher test isolation

### Risk Assessment Summary
- HIGH (score ≥6): R-001 (SEC: crypto implementation), R-002 (SEC: zeroize in WASM)
- MEDIUM (score 4): R-003 (TECH: SW-WASM bridge), R-004 (SEC: JWT in WASM), R-005 (TECH: Dioxus maturity)
- No CRITICAL risks (score = 9)

## Step 4: Coverage Plan & Execution Strategy

### Coverage Summary
- Total: 72 scenarios (22 Unit, 27 Integration, 21 E2E, 2 Static)
- P0: 33 scenarios (core crypto, auth, security, pairing, push)
- P1: 28 scenarios (error handling, key rotation, UI flows)
- P2: 10 scenarios (compatibility, secondary flows)
- P3: 1 scenario (performance benchmarks)

### Execution Strategy
- PR: Unit + Integration P0+P1 (<10 min)
- Nightly: Full Unit + Integration + E2E P0+P1 (<30 min)
- Weekly: All + Browser compat + Perf (<60 min)

### Resource Estimates
- Total: ~65–109 hours, ~3–5 weeks
- P0: ~30–50h | P1: ~25–40h | P2: ~8–15h | P3: ~2–4h

### Quality Gates
- P0: 100% pass (merge blocker)
- P1: ≥95% pass (release blocker)
- Crypto module: 100% line coverage
- Overall: ≥80% coverage target
- HIGH risk mitigations: must be complete before release

## Step 5: Output Generation & Validation

### Documents Generated
1. `_bmad-output/test-artifacts/test-design-architecture.md` (Architecture team doc)
2. `_bmad-output/test-artifacts/test-design-qa.md` (QA execution recipe)
3. `_bmad-output/test-artifacts/test-design/zeroclaw-webpush-dashboard-handoff.md` (BMAD handoff)

### Validation Status: PASS
- Architecture doc: ~180 lines, actionable-first, no test code
- QA doc: complete coverage plan, interval estimates, tool-based execution
- Handoff doc: all sections populated, risk-to-story mapping complete
- Cross-document consistency: verified (risk IDs, priorities, blockers)
- Checklist criteria: all satisfied
