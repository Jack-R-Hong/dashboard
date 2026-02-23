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

# Test Design for QA: ZeroClaw WebPush Dashboard

**Purpose:** Test execution recipe for QA. Defines what to test, how to test it, and what QA needs from other teams.

**Date:** 2026-02-23
**Author:** TEA Master Test Architect
**Status:** Draft
**Project:** ZeroClaw WebPush Dashboard

**Related:** See Architecture doc (`test-design-architecture.md`) for testability concerns and architectural blockers.

---

## Executive Summary

**Scope:** Full system-level test design for ZeroClaw WebPush Dashboard MVP -- security-first push notification dashboard with dual-layer encryption (WebPush RFC 8291 + XChaCha20-Poly1305). Full Rust stack (Dioxus 0.7.3 WASM + Axum).

**Risk Summary:**

- Total Risks: 10 (2 high-priority score >= 6, 3 medium, 5 low)
- Critical Categories: SEC (encryption correctness, zeroize in WASM), TECH (SW-WASM bridge, framework maturity)

**Coverage Summary:**

- P0 tests: ~33 (crypto correctness, auth, security, pairing, push delivery)
- P1 tests: ~28 (error handling, key rotation, UI flows, subscription management)
- P2 tests: ~10 (browser compatibility, secondary flows, rate limiting)
- P3 tests: ~1 (performance benchmarks)
- **Total**: ~72 tests (~3-5 weeks with 1 developer)

---

## Not in Scope

| Item | Reasoning | Mitigation |
|------|-----------|------------|
| **Multi-user / multi-tenant** | MVP is single-user only (SCALE-001) | No multi-tenancy testing needed |
| **Notification persistence / history** | Out of scope for MVP (explicitly deferred) | In-memory display testing only |
| **Mobile native apps** | Web-only for MVP | Browser testing covers all platforms |
| **web-push-core internal tests** | Separate crate with its own test suite | Covered by upstream library tests |
| **ZeroClaw daemon internals** | External framework, tested independently | Integration tested via Channel trait boundary |

---

## Dependencies & Test Blockers

**Source:** See Architecture doc "Quick Guide" for detailed mitigation plans.

### Dev Dependencies (Pre-Implementation)

1. **E2E Encryption Test Vectors** -- Dev -- Pre-implementation
   - QA needs known input/output pairs for XChaCha20-Poly1305 and X25519
   - Without these, crypto test correctness cannot be verified

2. **Push Service Mock Strategy** -- Dev -- Pre-implementation
   - QA needs a way to simulate push service responses (201/404/410/429)
   - Without this, push delivery integration tests cannot run offline

### QA Infrastructure Setup

1. **Test Data Helpers** -- Dev/QA
   - SQLCipher in-memory database initialization with seed data
   - Subscription, key, and pairing record factories
   - Auto-cleanup after each test

2. **Test Environments**
   - Local: `cargo test` + `wasm-pack test --headless --chrome`
   - CI: GitHub Actions with Rust toolchain + wasm-pack + headless browser

**Rust test data factory pattern:**

```rust
#[cfg(test)]
mod test_helpers {
    use crate::types::*;
    use uuid::Uuid;

    pub fn create_test_subscription() -> PushSubscription {
        PushSubscription {
            id: Uuid::new_v4().to_string(),
            endpoint: "https://fcm.googleapis.com/fcm/send/test-123".into(),
            p256dh: vec![1; 65],
            auth: vec![2; 16],
            active: true,
        }
    }

    pub fn create_test_key_pair() -> (E2ePrivateKey, E2ePublicKey) {
        let secret = x25519_dalek::StaticSecret::random_from_rng(rand::rngs::OsRng);
        let public = x25519_dalek::PublicKey::from(&secret);
        (E2ePrivateKey(secret), E2ePublicKey(public))
    }
}
```

---

## Risk Assessment

**Full risk details in Architecture doc. This section summarizes risks relevant to QA test planning.**

### High-Priority Risks (Score >= 6)

| Risk ID | Category | Description | Score | QA Test Coverage |
|---------|----------|-------------|-------|-----------------|
| **R-001** | SEC | E2E encryption implementation error | **6** | CRYPTO-UNIT-001..010, CRYPTO-WASM-001..003: roundtrip, wrong-key, nonce uniqueness on both targets |
| **R-002** | SEC | Zeroize ineffective in WASM | **6** | CRYPTO-WASM-003: native vs WASM zeroize parity test |

### Medium/Low-Priority Risks

| Risk ID | Category | Description | Score | QA Test Coverage |
|---------|----------|-------------|-------|-----------------|
| R-003 | TECH | SW-WASM bridge message drops | 4 | SW-E2E-002..003: postMessage contract verification |
| R-004 | SEC | JWT accessible in WASM memory | 4 | SEC-INT-002: verify no localStorage/sessionStorage token persistence |
| R-005 | TECH | Dioxus 0.7.x maturity | 4 | UI-E2E-001..010: functional E2E tests catch framework regressions |
| R-006..R-010 | Mixed | Low-priority risks | 1-3 | Covered by standard integration and unit tests |

---

## Entry Criteria

- [ ] All requirements agreed upon by Dev and Jack
- [ ] Test environment operational (`cargo test` and `wasm-pack test` run successfully)
- [ ] Test data factories ready (in-memory SQLCipher, subscription/key generators)
- [ ] Pre-implementation blockers resolved (test vectors, push mock strategy)
- [ ] Feature code deployed to local dev environment

## Exit Criteria

- [ ] All P0 tests passing (100%)
- [ ] All P1 tests passing or failures triaged and accepted (>= 95%)
- [ ] No open high-severity bugs related to encryption or auth
- [ ] WASM and native crypto parity verified
- [ ] No plaintext leaks detected at any layer

---

## Test Coverage Plan

**IMPORTANT:** P0/P1/P2/P3 = **priority and risk level** (what to focus on if time-constrained), NOT execution timing. See "Execution Strategy" for when tests run.

### P0 (Critical)

**Criteria:** Blocks core functionality + High risk (>= 6) + No workaround

| Test ID | Requirement | Test Level | Risk Link | Notes |
|---------|-------------|------------|-----------|-------|
| **CRYPTO-UNIT-001** | XChaCha20 encrypt-decrypt roundtrip | Unit | R-001 | Known test vectors |
| **CRYPTO-UNIT-002** | Decrypt with wrong key fails | Unit | R-001 | Must return error, not garbage |
| **CRYPTO-UNIT-003** | 24-byte nonce generated per message | Unit | R-001 | SEND-003 |
| **CRYPTO-UNIT-004** | Nonce uniqueness (1000 encryptions) | Unit | R-001 | Statistical uniqueness |
| **CRYPTO-UNIT-005** | X25519 shared secret matches both sides | Unit | R-001 | KEY-004 |
| **CRYPTO-UNIT-006** | X25519 key pair generation valid | Unit | R-001 | KEY-001 |
| **CRYPTO-UNIT-007** | Zeroize clears key material (native) | Unit | R-002 | KEY-008 |
| **CRYPTO-WASM-001** | XChaCha20 roundtrip matches native in WASM | Unit (WASM) | R-001 | Cross-target parity |
| **CRYPTO-WASM-002** | X25519 DH matches native in WASM | Unit (WASM) | R-001 | Cross-target parity |
| **AUTH-UNIT-001** | Valid 6-digit OTP accepted | Unit | -- | AUTH-001 |
| **AUTH-UNIT-002** | Invalid OTP rejected | Unit | -- | AUTH-001 |
| **AUTH-UNIT-003** | Expired OTP rejected (>5min) | Unit | -- | AUTH-003 |
| **AUTH-UNIT-004** | OTP constant-time comparison | Unit | R-008 | Verify `subtle` crate usage |
| **AUTH-UNIT-005** | JWT generation correct claims | Unit | -- | AUTH-005 |
| **AUTH-UNIT-006** | JWT valid token passes | Unit | -- | SEC-006 |
| **AUTH-UNIT-007** | JWT expired token rejected | Unit | -- | SEC-006 |
| **AUTH-UNIT-008** | JWT invalid signature rejected | Unit | -- | SEC-006 |
| **AUTH-INT-001** | Full pairing: OTP -> keys -> JWT | Integration | -- | AUTH-001..008 |
| **DB-INT-001** | SQLCipher opens with correct key | Integration | R-009 | SEC-004 |
| **DB-INT-002** | SQLCipher rejects wrong password | Integration | R-009 | SEC-004 |
| **PUSH-UNIT-001** | E2E wrapper: plaintext -> ciphertext -> SendRequest | Unit | R-001 | SEND-002, SEND-004 |
| **PUSH-UNIT-002** | VAPID signing in request | Unit | -- | SEND-005 |
| **PUSH-INT-001** | Channel send() with mock push service | Integration | R-001 | SEND-001 |
| **API-INT-001** | POST /pair: valid OTP -> JWT + keys | Integration | -- | API-001 |
| **API-INT-002** | POST /pair: invalid OTP -> error | Integration | -- | API-001 |
| **API-INT-003** | POST /subscribe: valid sub registered | Integration | -- | API-002 |
| **API-INT-005** | GET /keys: returns server pubkey | Integration | -- | API-004 |
| **API-INT-006** | POST /keys/rotate: new key pair | Integration | -- | API-005 |
| **API-INT-010** | All JWT endpoints reject 401 | Integration | R-004 | SEC-005 |
| **SEC-INT-001** | No plaintext in server logs | Integration | R-001 | SEC-002 |
| **SEC-INT-002** | No token in browser storage | E2E | R-004 | AUTH-007 |
| **SEC-UNIT-001** | Reject non-HTTPS endpoints | Unit | -- | SUB-003 |
| **SEC-UNIT-002** | Reject unknown push hosts | Unit | -- | SUB-003 |
| **SEC-E2E-001** | sw.js has no crypto imports | Static | -- | SEC-008 |
| **SEC-E2E-002** | Full flow: no plaintext at any layer | E2E | R-001 | SEC-002 |
| **UI-E2E-001** | Pairing: OTP -> pair -> dashboard | E2E | -- | UI-001, UI-002 |
| **UI-E2E-002** | Notification: receive -> decrypt -> display | E2E | R-001 | UI-003, RECV-008 |
| **UI-E2E-003** | Credential auto-hide + reveal | E2E | -- | RECV-009 |
| **SW-E2E-001** | Service Worker registered | E2E | R-003 | -- |
| **SW-E2E-002** | Push -> generic notification shown | E2E | R-003 | RECV-001 |
| **SW-E2E-003** | Push -> postMessage to WASM | E2E | R-003 | RECV-002 |

**Total P0:** ~33 tests

---

### P1 (High)

**Criteria:** Important features + Medium risk (3-4) + Common workflows

| Test ID | Requirement | Test Level | Risk Link | Notes |
|---------|-------------|------------|-----------|-------|
| **CRYPTO-UNIT-008** | Tampered ciphertext fails | Unit | R-001 | Integrity check |
| **CRYPTO-UNIT-009** | Empty payload encrypt/decrypt | Unit | -- | Edge case |
| **CRYPTO-UNIT-010** | Large payload (4KB+) | Unit | -- | Edge case |
| **CRYPTO-UNIT-011** | Argon2id consistent output | Unit | -- | SEC-004 |
| **CRYPTO-WASM-003** | Zeroize behavior in WASM | Unit (WASM) | R-002 | Parity test |
| **AUTH-UNIT-009** | Refresh token single-use rotation | Unit | -- | AUTH-006 |
| **AUTH-UNIT-010** | Refresh token 7-day expiry | Unit | -- | AUTH-006 |
| **AUTH-INT-002** | JWT refresh flow | Integration | -- | AUTH-008 |
| **DB-INT-003** | Subscription CRUD + soft-delete | Integration | -- | SUB-004, SUB-007 |
| **DB-INT-004** | Key storage CRUD + rotate | Integration | -- | KEY-003, KEY-006 |
| **DB-INT-005** | Pairing state CRUD + revoke | Integration | -- | AUTH-001 |
| **DB-INT-006** | Schema migration on empty DB | Integration | -- | -- |
| **DB-INT-009** | Endpoint validation (HTTPS + hosts) | Integration | -- | SUB-003 |
| **PUSH-UNIT-003** | TTL defaults 24 hours | Unit | -- | SEND-006 |
| **PUSH-INT-002** | Handle 201 (success) | Integration | -- | SEND-007 |
| **PUSH-INT-003** | Handle 410 (gone) -> mark inactive | Integration | -- | SEND-007 |
| **PUSH-INT-004** | Handle 429 (rate limit) -> retry | Integration | -- | SEND-007 |
| **PUSH-INT-005** | Audit log per send attempt | Integration | -- | SEND-008 |
| **API-INT-004** | POST /unsubscribe: soft-delete | Integration | -- | API-003 |
| **API-INT-007** | POST /test: test notification | Integration | -- | API-006 |
| **API-INT-008** | POST /auth/refresh: new tokens | Integration | -- | API-007 |
| **API-INT-011** | Error format (ApiError) | Integration | -- | -- |
| **API-INT-012** | Input validation (malformed OTP, URL) | Integration | -- | SEC-010 |
| **SEC-UNIT-003** | Errors never leak internal state | Unit | -- | -- |
| **UI-E2E-004** | Push status indicator states | E2E | -- | UI-004 |
| **UI-E2E-005** | Settings page functional | E2E | -- | UI-005 |
| **UI-E2E-006** | Key rotation UI flow | E2E | -- | UI-006 |
| **UI-E2E-007** | Actionable error messages | E2E | -- | UI-008 |
| **UI-E2E-008** | Category rendering (4 types) | E2E | -- | RECV-008 |
| **COMPAT-E2E-001** | Chrome: full test | E2E | -- | PORT-002 |
| **COMPAT-E2E-002** | Firefox: full test | E2E | -- | PORT-002 |

**Total P1:** ~28 tests

---

### P2 (Medium)

**Criteria:** Secondary features + Low risk + Edge cases

| Test ID | Requirement | Test Level | Risk Link | Notes |
|---------|-------------|------------|-----------|-------|
| **DB-INT-007** | Concurrent access (WAL) | Integration | R-009 | REL-003 |
| **DB-INT-008** | DB integrity check | Integration | R-009 | REL-003 |
| **API-INT-009** | GET /health returns 200 | Integration | -- | API-008 |
| **SEC-INT-003** | Rate limit: 5 attempts/5min | Integration | -- | Edge case |
| **UI-E2E-009** | Responsive layout (>=768px) | E2E | -- | UI-010 |
| **UI-E2E-010** | TailwindCSS only (static check) | Static | -- | UI-009 |
| **SW-E2E-004** | Notification click -> focus | E2E | -- | RECV-010 |
| **COMPAT-E2E-003** | Edge: smoke test | E2E | -- | PORT-002 |
| **COMPAT-E2E-004** | Safari: smoke test | E2E | -- | PORT-002 |

**Total P2:** ~10 tests (note: 9 listed, some scenarios combine)

---

### P3 (Low)

**Criteria:** Nice-to-have + Benchmarks

| Test ID | Requirement | Test Level | Notes |
|---------|-------------|------------|-------|
| **DB-INT-010** | DB query latency <50ms | Integration | PERF-004 benchmark |

**Total P3:** ~1 test

---

## Execution Strategy

**Philosophy:** Run everything in PRs if under 15 minutes. Rust's `cargo test` and `wasm-pack test` are fast. Only defer expensive operations.

### Every PR: Rust Tests (~5-10 min)

**All unit + integration tests** via `cargo test`:

- All crypto unit tests (native target)
- All auth, DB, API, push integration tests
- Security static analysis (sw.js check)
- Total: ~49 Rust tests (P0 + P1 + P2 + P3)

**WASM tests** via `wasm-pack test --headless --chrome`:

- CRYPTO-WASM-001, 002, 003
- Total: ~3 WASM tests

### Nightly: E2E Browser Tests (~15-30 min)

**All E2E tests** with headless browser:

- Pairing flow, notification receive/decrypt, settings, category rendering
- Service Worker registration and postMessage contract
- Total: ~21 E2E tests

**Why nightly:** Requires browser launch, Service Worker setup, and push subscription -- slower than unit tests.

### Weekly: Browser Compatibility (~30-60 min)

- Chrome full test, Firefox full test, Edge smoke, Safari smoke
- Run manually or in CI with browser matrix

---

## QA Effort Estimate

| Priority | Count | Effort Range | Notes |
|----------|-------|--------------|-------|
| P0 | ~33 | ~30-50 hours | Complex crypto setup, browser E2E, security verification |
| P1 | ~28 | ~25-40 hours | Standard integration, UI flows, error handling |
| P2 | ~10 | ~8-15 hours | Edge cases, compatibility smoke tests |
| P3 | ~1 | ~2-4 hours | Performance benchmark setup |
| **Total** | **~72** | **~65-109 hours** | **1 developer, ~3-5 weeks** |

**Assumptions:**

- Includes test design, implementation, debugging, CI integration
- Excludes ongoing maintenance (~10% effort)
- Assumes test infrastructure (factories, mock server) ready
- Single developer writing all tests alongside implementation

---

## Tooling & Access

| Tool or Service | Purpose | Access Required | Status |
|-----------------|---------|-----------------|--------|
| Rust stable toolchain | Build + unit/integration tests | Install via rustup | Ready |
| wasm-pack | WASM target testing | Install via cargo | Ready |
| Headless Chrome | E2E browser tests | System install or CI image | Ready |
| web-push-core (local) | Push service library | `../web-push` workspace | Ready |

---

## Interworking & Regression

| Service/Component | Impact | Regression Scope | Validation |
|-------------------|--------|------------------|------------|
| **web-push-core** | Push delivery dependency | web-push-core's own tests must pass | Run `cargo test` in `../web-push` workspace |
| **ZeroClaw daemon** | Channel trait consumer | Channel trait integration tests | PUSH-INT-001 validates trait compliance |
| **Browser Push Services** | External push relay | N/A (external, mocked in tests) | Manual smoke test with real push service |

**Regression strategy:**

- `cargo test` in dashboard project covers all Rust-level regression
- E2E tests cover UI regression
- web-push-core tests run independently in its own workspace

---

## Appendix A: Code Examples & Tagging

**Rust test tagging via module organization:**

```rust
// tests/crypto_test.rs - P0 crypto tests
#[cfg(test)]
mod crypto_tests {
    use zeroclaw_dashboard::crypto::e2e::*;

    #[test]
    fn test_encryption_xchacha20_roundtrip_succeeds() {
        let key = generate_test_key();
        let plaintext = b"Your BTC balance: $42,069";

        let (ciphertext, nonce) = encrypt(plaintext, &key).unwrap();

        assert_ne!(&ciphertext[..], plaintext);

        let decrypted = decrypt(&ciphertext, &nonce, &key).unwrap();
        assert_eq!(&decrypted[..], plaintext);
    }

    #[test]
    fn test_encryption_wrong_key_fails() {
        let key1 = generate_test_key();
        let key2 = generate_test_key();
        let plaintext = b"sensitive credential";

        let (ciphertext, nonce) = encrypt(plaintext, &key1).unwrap();

        assert!(decrypt(&ciphertext, &nonce, &key2).is_err());
    }
}
```

**Run specific test modules:**

```bash
# Run only crypto tests
cargo test crypto_test

# Run only auth tests
cargo test auth_test

# Run WASM tests
wasm-pack test --headless --chrome

# Run all tests
cargo test
```

---

## Appendix B: Knowledge Base References

- **Risk Governance**: `risk-governance.md` -- Risk scoring methodology (P x I, score >= 6 requires mitigation)
- **Test Levels Framework**: `test-levels-framework.md` -- E2E vs Integration vs Unit selection rules
- **Test Quality**: `test-quality.md` -- DoD: no hard waits, <300 lines, <1.5 min, self-cleaning
- **ADR Quality Readiness**: `adr-quality-readiness-checklist.md` -- 8-category, 29-criteria NFR assessment

---

**Generated by:** TEA Master Test Architect
**Workflow:** `_bmad/tea/testarch/test-design`
