---
title: 'TEA Test Design -> BMAD Handoff Document'
version: '1.0'
workflowType: 'testarch-test-design-handoff'
inputDocuments:
  - '_bmad-output/test-artifacts/test-design-architecture.md'
  - '_bmad-output/test-artifacts/test-design-qa.md'
sourceWorkflow: 'testarch-test-design'
generatedBy: 'TEA Master Test Architect'
generatedAt: '2026-02-23'
projectName: 'ZeroClaw WebPush Dashboard'
---

# TEA -> BMAD Integration Handoff

## Purpose

This document bridges TEA's test design outputs with BMAD's epic/story decomposition workflow (`create-epics-and-stories`). It provides structured integration guidance so that quality requirements, risk assessments, and test strategies flow into implementation planning.

## TEA Artifacts Inventory

| Artifact | Path | BMAD Integration Point |
|----------|------|------------------------|
| Test Design Architecture | `_bmad-output/test-artifacts/test-design-architecture.md` | Epic quality requirements, architectural blockers |
| Test Design QA | `_bmad-output/test-artifacts/test-design-qa.md` | Story acceptance criteria, test coverage matrix |
| Risk Assessment | (embedded in both documents) | Epic risk classification, story priority |
| Coverage Strategy | (embedded in QA document) | Story test requirements, P0/P1/P2/P3 |

## Epic-Level Integration Guidance

### Risk References

The following P0/P1 risks should appear as epic-level quality gates:

- **R-001 (SEC, Score 6)**: E2E encryption correctness -- Any epic involving crypto module must include roundtrip and wrong-key tests as acceptance criteria
- **R-002 (SEC, Score 6)**: Zeroize in WASM -- Epics touching sensitive data types must verify zeroize behavior on WASM target
- **R-003 (TECH, Score 4)**: SW-WASM bridge reliability -- Epics involving push notification reception must include postMessage contract tests

### Quality Gates

| Epic Domain | Recommended Gate | Source |
|-------------|-----------------|--------|
| Crypto / Key Management | 100% crypto unit test coverage, native+WASM parity verified | R-001 |
| Authentication / Pairing | OTP constant-time comparison verified, JWT lifecycle tests pass | AUTH-001..008 |
| Push Delivery | Mock push service integration tests pass (201/404/410/429) | PUSH-INT-001..005 |
| Service Worker | sw.js static analysis clean (no crypto imports), postMessage verified | SEC-E2E-001, SW-E2E-002..003 |
| Dashboard UI | All 4 category types render correctly, credential auto-hide works | UI-E2E-002..003, UI-E2E-008 |

## Story-Level Integration Guidance

### P0/P1 Test Scenarios -> Story Acceptance Criteria

The following critical test scenarios MUST be included as acceptance criteria in their respective stories:

| Test Scenario | Acceptance Criterion | Suggested Story |
|---------------|---------------------|-----------------|
| CRYPTO-UNIT-001: XChaCha20 roundtrip | "Encryption roundtrip test passes with known test vectors" | Crypto module story |
| CRYPTO-WASM-001: WASM crypto parity | "Crypto results match between native and WASM targets" | Crypto module story |
| AUTH-INT-001: Full pairing flow | "OTP pairing produces valid JWT and exchanged E2E keys" | Pairing story |
| SEC-E2E-002: No plaintext leak | "Security audit confirms no plaintext at any intermediate layer" | Security verification story |
| SW-E2E-003: Push postMessage | "Service Worker forwards e2eCiphertext to WASM via postMessage" | Service Worker story |
| UI-E2E-003: Credential auto-hide | "Credential notifications are hidden by default, reveal on click, auto-hide after 10s" | Notification UI story |

### Data-TestId Requirements

For E2E test automation, the following `data-testid` attributes should be included in story implementation:

| Component | Attribute | Purpose |
|-----------|-----------|---------|
| PairingForm | `data-testid="otp-input"` | OTP input field targeting |
| PairingForm | `data-testid="pair-button"` | Submit button targeting |
| NotificationCard | `data-testid="notification-card"` | Notification element targeting |
| NotificationCard | `data-testid="category-badge"` | Category badge verification |
| NotificationCard | `data-testid="reveal-button"` | Credential reveal button |
| PushStatus | `data-testid="push-status"` | Subscription status indicator |
| Settings | `data-testid="rotate-keys-button"` | Key rotation button |
| Settings | `data-testid="test-notification-button"` | Test notification button |

## Risk-to-Story Mapping

| Risk ID | Category | P x I | Recommended Story/Epic | Test Level |
|---------|----------|-------|------------------------|------------|
| R-001 | SEC | 2x3=6 | Epic 1 (Crypto/Key Management) | Unit + Unit(WASM) |
| R-002 | SEC | 2x3=6 | Epic 1 (Crypto/Key Management) | Unit(WASM) |
| R-003 | TECH | 2x2=4 | Epic 4 (Service Worker/Push Reception) | E2E |
| R-004 | SEC | 2x2=4 | Epic 2 (Authentication/Pairing) | E2E + Integration |
| R-005 | TECH | 2x2=4 | All epics (framework dependency) | E2E |
| R-006 | TECH | 1x3=3 | Epic 1 (Build/Dependencies) | CI pipeline |
| R-007 | OPS | 1x2=2 | Epic 3 (Push Delivery) | Integration |
| R-008 | SEC | 1x3=3 | Epic 2 (Authentication) | Unit |
| R-009 | DATA | 1x3=3 | Epic 1 (Database Setup) | Integration |
| R-010 | PERF | 1x1=1 | Epic 4 (WASM Decryption) | Benchmark |

## Recommended BMAD -> TEA Workflow Sequence

1. **TEA Test Design** (`testarch-test-design`) -> produces this handoff document
2. **BMAD Create Epics & Stories** -> consumes this handoff, embeds quality requirements
3. **TEA ATDD** (`testarch-atdd`) -> generates acceptance tests per story
4. **BMAD Implementation** -> developers implement with test-first guidance
5. **TEA Automate** (`testarch-automate`) -> generates full test suite
6. **TEA Trace** (`testarch-trace`) -> validates coverage completeness

## Phase Transition Quality Gates

| From Phase | To Phase | Gate Criteria |
|------------|----------|---------------|
| Test Design | Epic/Story Creation | All P0 risks have mitigation strategy (R-001, R-002 addressed) |
| Epic/Story Creation | ATDD | Stories have acceptance criteria from test design |
| ATDD | Implementation | Failing acceptance tests exist for all P0/P1 scenarios |
| Implementation | Test Automation | All acceptance tests pass |
| Test Automation | Release | Trace matrix shows >= 80% coverage of P0/P1 requirements |
