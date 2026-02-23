---
stepsCompleted: ['step-01-detect-mode', 'step-02-load-context', 'step-03-risk-and-testability', 'step-04-coverage-plan', 'step-05-generate-output']
lastStep: 'step-05-generate-output'
lastSaved: '2026-02-23'
workflowType: 'testarch-test-design'
inputDocuments:
  - '_bmad/docs/prd.md'
  - '_bmad/docs/architecture.md'
  - '_bmad/docs/epics.md'
---

# Test Design for Architecture: ZeroClaw WebPush Dashboard

**Purpose:** Architectural concerns, testability gaps, and NFR requirements for review by Dev team. Serves as a contract between QA and Engineering on what must be addressed before test development begins.

**Date:** 2026-02-23
**Author:** TEA Master Test Architect
**Status:** Architecture Review Pending
**Project:** ZeroClaw WebPush Dashboard
**PRD Reference:** `_bmad/docs/prd.md`
**Architecture Reference:** `_bmad/docs/architecture.md`

---

## Executive Summary

**Scope:** System-level test design for the ZeroClaw WebPush Dashboard MVP -- a full-Rust, security-first, self-hosted push notification dashboard with dual-layer encryption.

**Business Context** (from PRD):

- **Problem:** No existing solution provides browser push capabilities AND zero-trust E2E encryption for sensitive data (credentials, financial, AI responses)
- **User:** Single technical user (Jack), self-hosted, personal use
- **Security Level:** Very High -- dual-layer encryption is the product's core value

**Architecture** (from ADR):

- **Key Decision 1:** Dual-layer encryption (WebPush RFC 8291 + XChaCha20-Poly1305 E2E)
- **Key Decision 2:** Full Rust stack (Dioxus 0.7.3 WASM + Axum)
- **Key Decision 3:** SQLCipher full-database encryption with Argon2id key derivation
- **Key Decision 4:** Service Worker as thin JS bridge (no crypto in SW)

**Expected Scale:** Single user, <100 notifications/day, up to 5 concurrent browser sessions.

**Risk Summary:**

- **Total risks**: 10
- **High-priority (score >= 6)**: 2 risks requiring immediate mitigation
- **Test effort**: ~72 scenarios (~3-5 weeks for 1 developer)

---

## Quick Guide

### BLOCKERS - Must Be Resolved Pre-Implementation

1. **R-001: E2E Encryption Test Vectors** -- Establish known input/output test vectors for XChaCha20-Poly1305 and X25519 DH before implementing crypto module. Without these, crypto correctness cannot be verified. (recommended owner: Dev)

2. **ASR-MOCK: Push Service Mock Strategy** -- Define how integration tests will simulate browser push service responses (201/404/410/429) without calling real FCM/Mozilla Push. (recommended owner: Dev)

**What we need from team:** Complete these 2 items pre-implementation or test development is blocked.

---

### HIGH PRIORITY - Team Should Validate

1. **R-002: Zeroize Behavior in WASM** -- Verify that the `zeroize` crate effectively clears memory in WASM target. WASM linear memory is accessible from JS. Recommend: run `wasm-bindgen-test` comparing memory state before/after zeroize, and document any WASM-specific limitations. (implementation phase)

2. **ASR-CROSS: Cross-Target Crypto Parity** -- Confirm `src/crypto/` module produces identical encryption/decryption results on both `wasm32-unknown-unknown` and native targets. CI must test both targets. (implementation phase)

3. **R-005: Dioxus 0.7.x Framework Maturity** -- Pin exact framework version and document any known Dioxus issues affecting fullstack server functions, WASM hydration, or Signal reactivity. (implementation phase)

**What we need from team:** Review recommendations and approve (or suggest changes).

---

### INFO ONLY - No Decisions Needed

1. **Test strategy**: 22 Unit / 27 Integration / 21 E2E / 2 Static Analysis (72 total)
2. **CI split**: `cargo test` (native) + `wasm-pack test` (WASM) + browser automation (E2E)
3. **Coverage**: 33 P0 + 28 P1 + 10 P2 + 1 P3 scenarios, risk-based classification
4. **Quality gates**: P0 100% pass, P1 >= 95% pass, crypto module 100% line coverage

---

## Risk Assessment

**Total risks identified**: 10 (2 high-priority, 3 medium, 5 low)

### High-Priority Risks (Score >= 6) - IMMEDIATE ATTENTION

| Risk ID | Category | Description | P | I | Score | Mitigation | Owner | Timeline |
|---------|----------|-------------|---|---|-------|------------|-------|----------|
| **R-001** | **SEC** | E2E encryption implementation error breaks all security guarantees | 2 | 3 | **6** | Known test vectors for both encryption layers; roundtrip, wrong-key, nonce uniqueness tests | Dev | Pre-implementation |
| **R-002** | **SEC** | Zeroize crate may not effectively clear WASM linear memory | 2 | 3 | **6** | WASM-specific memory audit; native+WASM parity tests; document limitations | Dev | Implementation |

### Medium-Priority Risks (Score 3-5)

| Risk ID | Category | Description | P | I | Score | Mitigation | Owner |
|---------|----------|-------------|---|---|-------|------------|-------|
| R-003 | TECH | Service Worker-WASM postMessage bridge drops or corrupts messages | 2 | 2 | 4 | Browser integration tests with real SW registration | Dev |
| R-004 | SEC | JWT in WASM memory accessible via JS interop | 2 | 2 | 4 | Short-lived tokens (1h), refresh rotation, verify no localStorage | Dev |
| R-005 | TECH | Dioxus 0.7.x framework immaturity | 2 | 2 | 4 | Pin version, test framework-specific behaviors | Dev |

### Low-Priority Risks (Score 1-2)

| Risk ID | Category | Description | P | I | Score | Action |
|---------|----------|-------------|---|---|-------|--------|
| R-006 | TECH | web-push-core local dependency unavailable in CI | 1 | 3 | 3 | CI workspace validation |
| R-007 | OPS | Browser push service temporary outage | 1 | 2 | 2 | Exponential backoff retry |
| R-008 | SEC | OTP timing attack despite constant-time plan | 1 | 3 | 3 | Verify `subtle::ConstantTimeEq` usage |
| R-009 | DATA | SQLCipher corruption loses pairing data | 1 | 3 | 3 | WAL mode + integrity checks |
| R-010 | PERF | WASM decryption latency exceeds 100ms | 1 | 1 | 1 | Benchmark on target hardware |

---

## Testability Concerns and Architectural Gaps

### ACTIONABLE CONCERNS - Must Be Addressed

#### 1. Blockers to Fast Feedback

| Concern | Impact | What Architecture Must Provide | Owner | Timeline |
|---------|--------|-------------------------------|-------|----------|
| **No push service mock strategy** | Cannot test push delivery without real FCM/Mozilla | HTTP mock server or response simulation for 201/404/410/429 | Dev | Pre-implementation |
| **No test data seeding** | Cannot inject specific DB states for edge case testing | Test helper module for SQLCipher in-memory DB with seed data | Dev | Implementation |

#### 2. Architectural Improvements Needed

1. **Cross-target test infrastructure**
   - **Current problem**: Shared crypto module (`src/crypto/`) must produce identical results on WASM and native, but no CI strategy for dual-target testing
   - **Required change**: CI pipeline runs `cargo test` AND `wasm-pack test --headless` for crypto module
   - **Impact if not fixed**: Crypto bugs could exist on one target but not the other
   - **Owner**: Dev
   - **Timeline**: Implementation

2. **Service Worker contract testing**
   - **Current problem**: `sw.js` operates in a separate JS context; no strategy to verify postMessage contract between SW and WASM
   - **Required change**: Define typed message schema (`{ type: "PUSH_RECEIVED", e2eCiphertext: string }`) and validate in integration tests
   - **Impact if not fixed**: Silent message drops between SW and WASM app
   - **Owner**: Dev
   - **Timeline**: Implementation

---

### Testability Assessment Summary

#### What Works Well

- Clean trait boundaries: ZeroClaw `Channel` trait provides a natural mock point
- Pure crypto functions: `src/crypto/` is side-effect-free -- highly testable with known vectors
- SQLite in-memory: `rusqlite` supports `:memory:` databases for fast, isolated DB tests
- Structured errors: `thiserror`-based error hierarchy enables precise error testing
- Well-defined API surface: 8 REST endpoints with typed request/response structs
- Clear module separation: components/, server/, crypto/, hooks/ map cleanly to test levels

#### Accepted Trade-offs (No Action Required)

- **No notification persistence in MVP** -- Simplifies testing (no history queries to validate)
- **Single-user design** -- No multi-tenancy testing needed, simplifies isolation

---

### Risk Mitigation Plans (High-Priority Risks)

#### R-001: E2E Encryption Implementation Error (Score: 6) - HIGH

**Mitigation Strategy:**

1. Establish known test vectors: fixed plaintext + fixed key + fixed nonce = expected ciphertext
2. Implement roundtrip tests (encrypt then decrypt recovers original plaintext)
3. Verify wrong-key rejection (decrypt with different key must fail)
4. Validate nonce uniqueness across 1000+ encryptions (no collisions)
5. Test both Layer 1 (RFC 8291 via web-push-core) and Layer 2 (XChaCha20-Poly1305) independently

**Owner:** Dev
**Timeline:** Pre-implementation (test vectors), Implementation (test code)
**Status:** Planned
**Verification:** All crypto unit tests pass on both native and WASM targets

#### R-002: Zeroize Not Effective in WASM (Score: 6) - HIGH

**Mitigation Strategy:**

1. Research `zeroize` crate's WASM compatibility (check crate documentation and issues)
2. Write native test that verifies memory is zeroed after `ZeroizeOnDrop`
3. Write equivalent WASM test using `wasm-bindgen-test` and compare behavior
4. If WASM zeroize is unreliable, document as known limitation and rely on short-lived data lifetime

**Owner:** Dev
**Timeline:** Implementation phase
**Status:** Planned
**Verification:** Parity test results documented; any limitations explicitly acknowledged

---

### Assumptions and Dependencies

#### Assumptions

1. `../web-push` local workspace is available at build time for `web-push-core` dependency
2. Dioxus 0.7.3 fullstack server functions work correctly for all 8 API endpoints
3. `wasm-pack test --headless` supports the `chacha20poly1305` and `x25519-dalek` crates in WASM
4. Browser push services (FCM/Mozilla Push) remain available and free for single-user volume

#### Dependencies

1. `web-push-core` library -- Required at build time (local path dependency)
2. `wasm-pack` -- Required for WASM testing in CI
3. Browser with Web Push support -- Required for E2E testing

#### Risks to Plan

- **Risk**: Dioxus 0.7.x has breaking changes in fullstack server functions
  - **Impact**: API endpoint tests may need rework
  - **Contingency**: Pin exact version, monitor Dioxus changelog

---

**End of Architecture Document**

**Next Steps for Dev Team:**

1. Review Quick Guide (blockers and high priority items)
2. Establish E2E encryption test vectors (R-001)
3. Define push service mock strategy
4. Validate WASM crypto parity approach

**Next Steps for QA:**

1. Refer to companion QA doc (`test-design-qa.md`) for test scenarios and execution strategy
2. Begin test infrastructure setup after blockers are resolved
