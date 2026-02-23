---
project_name: "ZeroClaw WebPush Dashboard"
user_name: "Jack"
date: "2026-02-23"
status: "complete"
stepsCompleted: [1, 2, 3, 4]
lastStep: 4
inputDocuments:
  - "_bmad/docs/prd.md"
  - "_bmad/docs/architecture.md"
totalEpics: 7
totalStories: 42
estimatedEffort: "89-178 hours"
---

# Epics and Stories: ZeroClaw WebPush Dashboard

> Implementation-ready epics and user stories derived from PRD and Architecture documents.

## Overview

This document breaks down the ZeroClaw WebPush Dashboard project into epics and user stories organized by user value. Each epic delivers complete, standalone functionality that enables users to accomplish meaningful outcomes.

**Project Scope:** MVP - Minimal viable product for secure, self-hosted push notification dashboard with dual-layer encryption.

**Key Technologies:**
- Dioxus 0.7.3 fullstack (WASM + Axum)
- Local web-push library (`../web-push`)
- SQLCipher for encrypted storage
- XChaCha20-Poly1305 for E2E encryption
- X25519 for key exchange

---

## Requirements Inventory

### Functional Requirements (74 FRs)

**Authentication & Pairing:**
- AUTH-001: System MUST support one-time OTP pairing flow
- AUTH-002: OTP MUST be 6 digits, numeric only
- AUTH-003: OTP MUST expire after 5 minutes
- AUTH-004: OTP MUST use constant-time comparison to prevent timing attacks
- AUTH-005: System MUST generate short-lived JWT (1 hour expiry) after successful pairing
- AUTH-006: System MUST support refresh tokens (7 day expiry, single-use rotation)
- AUTH-007: JWT and refresh tokens MUST be stored in memory only (not localStorage)
- AUTH-008: System MUST provide `/api/auth/refresh` endpoint
- AUTH-009: User MUST be able to unpair device from ZeroClaw CLI

**Push Subscription Management:**
- SUB-001: Dashboard MUST request push notification permission from browser during pairing
- SUB-002: Dashboard MUST register push subscription with gateway after permission granted
- SUB-003: System MUST validate push subscription endpoints are HTTPS and from known push services
- SUB-004: System MUST store subscriptions in SQLCipher DB
- SUB-005: Dashboard MUST detect expired subscriptions and prompt re-subscription
- SUB-006: System MUST provide `/api/webpush/subscribe` (POST) and `/api/webpush/unsubscribe` (POST) endpoints
- SUB-007: Unsubscribe MUST soft-delete subscription (set active=0) rather than hard delete

**Notification Delivery (Server-Side):**
- SEND-001: WebPushChannel MUST implement ZeroClaw Channel trait
- SEND-002: System MUST encrypt notification content with XChaCha20-Poly1305 before sending (Layer 2 E2E)
- SEND-003: System MUST generate random 24-byte nonce for each notification
- SEND-004: System MUST send E2E ciphertext via web-push-core PushService (applies Layer 1 RFC 8291)
- SEND-005: System MUST use VAPID authentication (RFC 8292) for all push requests
- SEND-006: System MUST support TTL (time-to-live) for notifications, default 24 hours
- SEND-007: System MUST handle push service responses: 201 (success), 404 (not found), 410 (gone), 429 (rate limit)
- SEND-008: System MUST log all send attempts to audit log
- SEND-009: System MUST support all three trigger types: AI events, scheduled tasks, manual
- SEND-010: System MUST support four data categories: financial, credential, ai_response, personal

**Notification Reception (Client-Side):**
- RECV-001: Service Worker MUST show generic notification "🔒 New encrypted message" (never plaintext)
- RECV-002: Service Worker MUST forward E2E ciphertext to Dioxus WASM app via postMessage
- RECV-003: WASM app MUST listen for Service Worker postMessage events
- RECV-004: WASM app MUST decrypt E2E ciphertext with XChaCha20-Poly1305
- RECV-005: WASM app MUST derive shared secret using X25519 DH
- RECV-006: WASM app MUST zeroize decrypted plaintext after rendering to UI
- RECV-007: Dashboard MUST display notifications in current session only (in-memory, no persistence)
- RECV-008: Dashboard MUST display category badge for each notification
- RECV-009: Credential category MUST auto-hide content until user clicks "Reveal"
- RECV-010: Notification click MUST focus dashboard window if open, or open new window if closed

**Key Management:**
- KEY-001: System MUST generate X25519 key pairs during pairing (both gateway and dashboard)
- KEY-002: Public keys MUST be exchanged during pairing flow
- KEY-003: Private keys MUST be stored in SQLCipher DB (gateway) or WASM memory (dashboard)
- KEY-004: System MUST derive shared secret using X25519 DH for encryption/decryption
- KEY-005: System MUST support manual E2E key rotation via `/api/webpush/keys/rotate`
- KEY-006: Key rotation MUST mark old keys inactive (not delete)
- KEY-007: System MUST provide `/api/webpush/keys` GET endpoint to fetch current server public key
- KEY-008: All sensitive key material MUST implement Zeroize + ZeroizeOnDrop

**User Interface:**
- UI-001: Dashboard MUST show pairing form on first visit (unauthenticated state)
- UI-002: Dashboard MUST show main dashboard view after successful pairing
- UI-003: Dashboard MUST show notification list with category-differentiated styling
- UI-004: Dashboard MUST show push subscription status indicator
- UI-005: Dashboard MUST provide Settings page with: Subscription Manager, Key Rotation, Test Notification
- UI-006: Security Panel MUST show current key info and rotation button
- UI-007: Test notification button MUST send simple test and show result
- UI-008: Error messages MUST be specific and actionable
- UI-009: Dashboard MUST use TailwindCSS utility classes (no custom CSS)
- UI-010: Dashboard MUST be responsive (desktop + tablet, mobile optional for MVP)

**API Endpoints:**
- API-001: POST `/api/webpush/pair` (OTP auth) - Initial pairing, exchange E2E keys, return JWT
- API-002: POST `/api/webpush/subscribe` (JWT auth) - Register push subscription
- API-003: POST `/api/webpush/unsubscribe` (JWT auth) - Remove push subscription
- API-004: GET `/api/webpush/keys` (JWT auth) - Fetch server E2E public key
- API-005: POST `/api/webpush/keys/rotate` (JWT auth) - Trigger E2E key rotation
- API-006: POST `/api/webpush/test` (JWT auth) - Send test notification
- API-007: POST `/api/auth/refresh` (Refresh Token auth) - Refresh JWT
- API-008: GET `/api/health` (no auth) - Health check

**Security:**
- SEC-001: System MUST use dual-layer encryption: RFC 8291 (transport) + XChaCha20-Poly1305 (E2E)
- SEC-002: No plaintext MUST be visible in: logs, push service, Service Worker, browser DevTools Network tab
- SEC-003: All secrets MUST be zeroized from memory after use
- SEC-004: Database MUST use SQLCipher with Argon2id-derived key
- SEC-005: All API endpoints (except /health) MUST require JWT authentication
- SEC-006: JWT MUST be validated for signature, expiry, and revocation
- SEC-007: System MUST use HTTPS for all API communication
- SEC-008: Service Worker MUST NOT decrypt E2E content
- SEC-009: Constant-time comparison MUST be used for OTP and token validation
- SEC-010: System MUST validate all user inputs

**Error Handling:**
- ERR-001: All error messages MUST be specific and actionable
- ERR-002: System MUST handle 10+ error scenarios with unique messages and fix suggestions

---

### Non-Functional Requirements (26 NFRs)

**Performance:**
- PERF-001: End-to-end notification latency < 5 seconds
- PERF-002: Dashboard initial load time < 2 seconds
- PERF-003: Decryption latency (WASM) < 100ms
- PERF-004: Database query latency < 50ms
- PERF-005: Support at least 10 notifications per minute

**Reliability:**
- REL-001: Push delivery success rate ≥ 99% (when subscription valid)
- REL-002: System uptime ≥ 99% (user responsibility for self-hosted)
- REL-003: Database corruption protection via SQLite WAL mode + SQLCipher integrity checks
- REL-004: Graceful degradation when push service unavailable (log, retry with backoff)

**Scalability:**
- SCALE-001: Support single user only (MVP scope)
- SCALE-002: Support up to 5 concurrent browser sessions (tabs/devices) per user
- SCALE-003: Minimal database size growth (no history persistence in MVP)

**Usability:**
- USE-001: Pairing flow MUST complete in < 1 minute
- USE-002: Error messages MUST provide actionable fix suggestions (100% coverage)
- USE-003: Credential category auto-hide MUST protect against shoulder surfing
- USE-004: UI MUST follow consistent design language (TailwindCSS)

**Maintainability:**
- MAINT-001: Code MUST follow Rust naming conventions (100% compliance)
- MAINT-002: All public APIs MUST have rustdoc comments (100% coverage)
- MAINT-003: Critical crypto functions MUST have unit tests (100% coverage)
- MAINT-004: Error types MUST use thiserror

**Portability:**
- PORT-001: Dashboard MUST run on Linux and macOS
- PORT-002: Dashboard MUST support Chrome, Firefox, Edge, Safari
- PORT-003: Single binary deployment (no external dependencies)

**Security (additional NFRs):**
- SEC-NFR-001: Zero security incidents in week 1 post-launch
- SEC-NFR-002: No plaintext visible in network traffic (security audit)
- SEC-NFR-003: All security requirements validated via audit

---

### Additional Requirements from Architecture

**Starter Template (Epic 1 Story 1):**
- ✅ Use Dioxus 0.7.3 bare-bones fullstack via `dx new zeroclaw-dashboard`
- Platform: Web | TailwindCSS: true | Fullstack: true
- Add local `../web-push` workspace dependencies

**Project Initialization:**
```bash
dx new zeroclaw-dashboard
cd zeroclaw-dashboard
# Add dependencies: web-push-core, web-push-server (path), chacha20poly1305, x25519-dalek, 
# zeroize, argon2, rusqlite (bundled-sqlcipher), jsonwebtoken, tokio, serde
```

**Infrastructure:**
- Self-hosted, localhost-first (127.0.0.1:8443)
- HTTPS required (self-signed cert for development)
- SQLCipher database: `~/.zeroclaw/dashboard.db`
- Master password for Argon2id key derivation
- systemd user service for production deployment

**Integration Requirements:**
- Local `web-push-core` at `../web-push/crates/core` (library mode)
- Optional `web-push-server` at `../web-push/crates/server` (HTTP mode)
- ZeroClaw Channel trait implementation
- Service Worker JS bridge (`sw.js`) adapted from `../web-push/sdk/sw.js`

**Database Schema:**
- `subscriptions` table: id, endpoint, p256dh, auth, created_at, last_used, user_agent, active
- `keys` table: key_id, key_type, key_data, created_at, expires_at, active
- `pairing` table: id, device_name, jwt_secret, e2e_pubkey, paired_at, last_seen
- `notifications` table: MVP deferred (in-memory only)

**Security Implementation:**
- All sensitive types implement `Zeroize` + `ZeroizeOnDrop`
- Constant-time comparison via `ring::constant_time` for OTP/tokens
- Structured logging with `tracing` (never log secrets)
- Service Worker MUST NOT import crypto libraries or decrypt E2E content

**API Error Format:**
```json
{
  "code": "MACHINE_READABLE_CODE",
  "message": "Human-readable message (no sensitive data)",
  "retry_after": null | u64
}
```

**Testing:**
- Unit tests: 100% crypto module coverage
- Integration tests: Pairing → subscribe → push → decrypt flow
- WASM tests: Service Worker bridge
- Browser tests: Chrome, Firefox, Edge, Safari

**Dependencies:**
- Crypto: `chacha20poly1305`, `x25519-dalek`, `argon2`, `zeroize`
- Database: `rusqlite` + `bundled-sqlcipher`
- WebPush: `web-push-core` (local path)
- Auth: `jsonwebtoken`
- UI: `dioxus` 0.7.3 (fullstack feature)
- Logging: `tracing`, `tracing-subscriber`
- Error handling: `thiserror`, `anyhow`

---

## Requirements Coverage Map

**Epic 1: Project Foundation & Infrastructure**
- No direct FRs (foundational setup)

**Epic 2: Secure Pairing & Authentication**
- AUTH-001, AUTH-002, AUTH-003, AUTH-004, AUTH-005, AUTH-006, AUTH-007, AUTH-008, AUTH-009
- KEY-001, KEY-002, KEY-003
- SEC-004, SEC-009
- API-001, API-007

**Epic 3: Push Subscription Management**
- SUB-001, SUB-002, SUB-003, SUB-004, SUB-005, SUB-006, SUB-007
- API-002, API-003

**Epic 4: Encrypted Notification Delivery (Server-Side)**
- SEND-001, SEND-002, SEND-003, SEND-004, SEND-005, SEND-006, SEND-007, SEND-008, SEND-009, SEND-010
- KEY-004, KEY-005, KEY-006, KEY-007, KEY-008
- SEC-001, SEC-005, SEC-007
- API-004, API-005, API-006

**Epic 5: Secure Notification Reception & Decryption (Client-Side)**
- RECV-001, RECV-002, RECV-003, RECV-004, RECV-005, RECV-006, RECV-007, RECV-008, RECV-009, RECV-010
- SEC-002, SEC-003, SEC-006, SEC-008

**Epic 6: User Interface & Error Handling**
- UI-001, UI-002, UI-003, UI-004, UI-005, UI-006, UI-007, UI-008, UI-009, UI-010
- ERR-001, ERR-002
- API-008

**Total Coverage:** 74 FRs across 6 epics

---

## Epic List

### Epic 1: Project Foundation & Infrastructure
**User Outcome:** Development environment ready with all dependencies, project structure, and core infrastructure configured.

**FRs Covered:** None (foundational setup)

**Technical Requirements:**
- Dioxus 0.7.3 starter template initialization
- Local `../web-push` workspace integration
- All crypto and database dependencies configured
- SQLCipher database schema created
- Project structure following Architecture patterns

---

### Epic 2: Secure Pairing & Authentication
**User Outcome:** Users can securely pair their browser with ZeroClaw Gateway using OTP and receive authenticated access via JWT.

**FRs Covered:** AUTH-001 through AUTH-009, KEY-001 through KEY-003, SEC-004, SEC-009, API-001, API-007

**Key Features:**
- One-time OTP pairing (6-digit, 5-minute expiry, constant-time validation)
- X25519 key pair generation and exchange
- JWT generation with 1-hour expiry
- Refresh token mechanism (7-day, single-use rotation)
- Memory-only token storage (no localStorage)
- SQLCipher database encryption setup

---

### Epic 3: Push Subscription Management
**User Outcome:** Users can register, manage, and re-subscribe browser push notifications with validated endpoints.

**FRs Covered:** SUB-001 through SUB-007, API-002, API-003

**Key Features:**
- Browser permission request flow
- Push subscription registration with validation (HTTPS, known services)
- Subscription storage in SQLCipher
- Expired subscription detection and re-subscription prompts
- Soft-delete for unsubscribe (audit trail)

---

### Epic 4: Encrypted Notification Delivery (Server-Side)
**User Outcome:** ZeroClaw agents, scheduled tasks, and manual triggers can securely send encrypted notifications with dual-layer encryption.

**FRs Covered:** SEND-001 through SEND-010, KEY-004 through KEY-008, SEC-001, SEC-005, SEC-007, API-004, API-005, API-006

**Key Features:**
- WebPushChannel trait implementation (ZeroClaw integration)
- Dual-layer encryption (Layer 2: XChaCha20-Poly1305, Layer 1: RFC 8291)
- web-push-core PushService integration
- VAPID authentication
- Support for 3 trigger types (AI, scheduled, manual) and 4 categories (financial, credential, ai_response, personal)
- Key rotation and management
- Audit logging

---

### Epic 5: Secure Notification Reception & Decryption (Client-Side)
**User Outcome:** Users can securely receive, decrypt, and view encrypted notifications in their browser with category-differentiated display.

**FRs Covered:** RECV-001 through RECV-010, SEC-002, SEC-003, SEC-006, SEC-008

**Key Features:**
- Service Worker (generic notification + postMessage bridge)
- WASM E2E decryption (XChaCha20-Poly1305)
- X25519 shared secret derivation
- In-memory notification display
- Category-specific UI (financial, credential, ai_response, personal)
- Credential auto-hide with reveal button
- Plaintext zeroization after rendering

---

### Epic 6: User Interface & Error Handling
**User Outcome:** Users can manage all dashboard features through an intuitive, responsive UI with actionable error messages.

**FRs Covered:** UI-001 through UI-010, ERR-001, ERR-002, API-008

**Key Features:**
- Pairing form (unauthenticated state)
- Main dashboard (notification list, status indicators)
- Settings page (subscription manager, key rotation, test notification)
- Security panel (key info, rotation controls)
- Responsive design (TailwindCSS, desktop + tablet)
- Specific, actionable error messages for 10+ scenarios
- Health check endpoint

---

## Epic Details

---

## Epic 1: Project Foundation & Infrastructure

**Goal:** Establish development environment with all dependencies, project structure, and core infrastructure configured for secure WebPush dashboard development.

**User Value:** Development environment ready for feature implementation.

---

### Story 1.1: Initialize Dioxus Project from Starter Template

As a developer,
I want to initialize the project using Dioxus 0.7.3 bare-bones fullstack template,
So that I have a clean starting point with Axum server and WASM frontend configured.

**Acceptance Criteria:**

**Given** the `../web-push` workspace is available at the parent directory level  
**When** I run `dx new zeroclaw-dashboard` with options: Platform=Web, TailwindCSS=true, Fullstack=true  
**Then** a new Dioxus project is created with:
- `Dioxus.toml` configured for fullstack mode
- `src/main.rs` with basic Dioxus app structure
- `tailwind.config.js` and `input.css` for TailwindCSS
- `assets/` directory for static files
- Project compiles successfully with `dx build`

**And** the project follows the directory structure from Architecture document:
- `src/components/` for UI components
- `src/server/` for server-only code
- `src/crypto/` for shared crypto logic
- `src/webpush/` for WebPush integration
- `src/hooks/` for Dioxus hooks
- `src/types/` for shared types

---

### Story 1.2: Configure Rust Dependencies

As a developer,
I want to add all required Rust dependencies to Cargo.toml,
So that crypto, database, and WebPush functionality is available.

**Acceptance Criteria:**

**Given** the initialized Dioxus project from Story 1.1  
**When** I add dependencies to `Cargo.toml`:
- Crypto: `chacha20poly1305`, `x25519-dalek`, `argon2`, `zeroize`
- Database: `rusqlite` with feature `bundled-sqlcipher`
- WebPush: `web-push-core = { path = "../web-push/crates/core" }`
- Auth: `jsonwebtoken`
- Async: `tokio` with features `full`
- Serialization: `serde` with features `derive`, `serde_json`
- Logging: `tracing`, `tracing-subscriber`
- Error handling: `thiserror`, `anyhow`
- UUID: `uuid` with features `v4`, `serde`

**Then** the project compiles without errors  
**And** `cargo build` succeeds  
**And** all dependencies resolve correctly including local `web-push-core` path

---

### Story 1.3: Setup SQLCipher Database Schema

As a developer,
I want to create the SQLCipher database schema with encryption,
So that sensitive data (keys, subscriptions, pairing) can be stored securely.

**Acceptance Criteria:**

**Given** `rusqlite` with `bundled-sqlcipher` is configured  
**When** I create the database initialization module in `src/server/db.rs`:
- Database file path: `~/.zeroclaw/dashboard.db`
- Encryption enabled via `PRAGMA key = '<derived-from-argon2>'`
- SQLite WAL mode enabled: `PRAGMA journal_mode = WAL`

**Then** the following tables are created:

```sql
CREATE TABLE IF NOT EXISTS subscriptions (
    id TEXT PRIMARY KEY,
    endpoint TEXT NOT NULL,
    p256dh BLOB NOT NULL,
    auth BLOB NOT NULL,
    created_at INTEGER NOT NULL,
    last_used INTEGER,
    user_agent TEXT,
    active INTEGER DEFAULT 1
);

CREATE TABLE IF NOT EXISTS keys (
    key_id TEXT PRIMARY KEY,
    key_type TEXT NOT NULL,
    key_data BLOB NOT NULL,
    created_at INTEGER NOT NULL,
    expires_at INTEGER,
    active INTEGER DEFAULT 1
);

CREATE TABLE IF NOT EXISTS pairing (
    id TEXT PRIMARY KEY,
    device_name TEXT NOT NULL,
    jwt_secret BLOB NOT NULL,
    e2e_pubkey BLOB NOT NULL,
    paired_at INTEGER NOT NULL,
    last_seen INTEGER
);
```

**And** database connection function accepts master password as argument  
**And** Argon2id is used to derive 256-bit encryption key from master password  
**And** database file is created at `~/.zeroclaw/` with correct permissions (0600)  
**And** database integrity check passes after creation

---

### Story 1.4: Create Project Module Structure

As a developer,
I want to create the module structure and entry points,
So that code is organized according to Architecture patterns.

**Acceptance Criteria:**

**Given** the Cargo dependencies from Story 1.2  
**When** I create module files with proper `mod.rs` exports:
- `src/components/mod.rs` (WASM-only, UI components)
- `src/server/mod.rs` (Server-only, `#[cfg(feature = "server")]`)
- `src/crypto/mod.rs` (Shared, compiles for both WASM + Native)
- `src/webpush/mod.rs` (Server-only, WebPush integration)
- `src/hooks/mod.rs` (WASM-only, `#[cfg(feature = "web")]`)
- `src/types/mod.rs` (Shared, serializable types)

**Then** each module exports placeholder structs/functions  
**And** conditional compilation attributes are correctly applied:
- `#[cfg(feature = "server")]` for server-only modules
- `#[cfg(feature = "web")]` for WASM-only modules
- No `cfg` for shared modules (crypto, types)

**And** `src/main.rs` imports all modules correctly  
**And** project compiles for both server and WASM targets  
**And** `dx build` produces WASM bundle without errors

---

### Story 1.5: Configure Development Environment & HTTPS

As a developer,
I want to configure HTTPS with self-signed certificate for localhost development,
So that Web Push API and Service Worker requirements are met.

**Acceptance Criteria:**

**Given** the Dioxus project from Story 1.4  
**When** I configure `Dioxus.toml` for HTTPS:
- Bind address: `127.0.0.1:8443`
- Generate self-signed certificate for `localhost`
- Configure TLS with cert and key paths

**Then** `dx serve` starts the server with HTTPS enabled  
**And** browser can access `https://localhost:8443` (with cert warning)  
**And** Service Worker registration is allowed (requires HTTPS or localhost)  
**And** Web Push API is accessible in browser DevTools

**And** development hot-reload works correctly over HTTPS  
**And** `.gitignore` excludes certificate files and `target/` directory

---

## Epic 2: Secure Pairing & Authentication

**Goal:** Enable secure OTP-based pairing between browser and ZeroClaw Gateway with JWT authentication and E2E key exchange.

**User Value:** Users can securely pair their browser with the gateway and receive authenticated access.

---

### Story 2.1: Implement Crypto Module Foundation

As a developer,
I want to create the crypto module with key generation and zeroization utilities,
So that X25519 key pairs and sensitive data can be handled securely.

**Acceptance Criteria:**

**Given** the project structure from Epic 1  
**When** I implement `src/crypto/keys.rs`:
- `generate_x25519_keypair()` -> `(PublicKey, PrivateKey)` using `x25519-dalek`
- `derive_shared_secret(my_private: &PrivateKey, their_public: &PublicKey)` -> `SharedSecret`
- All key types implement `Zeroize` + `ZeroizeOnDrop`

**Then** key generation produces valid 32-byte keys  
**And** shared secret derivation matches on both sides (Alice/Bob test)  
**And** unit tests verify:
- Key pairs are generated correctly
- Shared secrets match when derived from exchanged keys
- Memory is zeroed after key drop (via zeroize test helper)

**And** all sensitive types are wrapped in newtype structs with `Zeroize` derive  
**And** no key material is logged or displayed in Debug output

**Complexity:** Medium

---

### Story 2.2: Implement XChaCha20-Poly1305 Encryption Module

As a developer,
I want to implement E2E encryption/decryption functions,
So that notification content can be encrypted with Layer 2 security.

**Acceptance Criteria:**

**Given** the crypto foundation from Story 2.1  
**When** I implement `src/crypto/e2e.rs`:
- `encrypt(plaintext: &[u8], key: &SharedSecret)` -> `Result<(Vec<u8>, Nonce)>`
- `decrypt(ciphertext: &[u8], nonce: &Nonce, key: &SharedSecret)` -> `Result<Vec<u8>>`
- Uses `XChaCha20Poly1305` from `chacha20poly1305` crate
- Generates random 24-byte nonce for each encryption

**Then** encryption roundtrip succeeds:
- Encrypt plaintext -> get ciphertext + nonce
- Decrypt with same key -> recover original plaintext
- Ciphertext differs from plaintext
- Nonce is 24 bytes and unique per message

**And** unit tests verify:
- Roundtrip encryption/decryption
- Wrong key fails decryption with error
- Tampered ciphertext fails authentication
- Nonce uniqueness (statistical test with 1000 encryptions)

**And** all plaintext is zeroized after encryption  
**And** decrypted plaintext is returned in zeroizable wrapper

**Complexity:** Medium

---

### Story 2.3: Implement OTP Generation and Validation (Server-Side)

As a developer,
I want to implement OTP pairing logic on the server,
So that browsers can initiate pairing with a 6-digit code.

**Acceptance Criteria:**

**Given** the database schema from Epic 1 Story 1.3  
**When** I implement `src/server/pairing.rs`:
- `generate_otp()` -> `String` (6 digits, cryptographically random)
- `validate_otp(input: &str, expected: &str)` -> `bool` using `ring::constant_time::verify_slices_are_equal`
- OTP stored in-memory with 5-minute expiry (using `tokio::time`)
- After validation, OTP is immediately invalidated

**Then** OTP generation produces 6-digit numeric string  
**And** validation uses constant-time comparison (no timing attacks)  
**And** expired OTPs (> 5 minutes) are rejected  
**And** used OTPs cannot be reused  
**And** invalid format inputs (non-numeric, wrong length) are rejected

**And** unit tests verify:
- OTP format (6 digits, all numeric)
- Constant-time validation (same timing for valid/invalid)
- Expiry after 5 minutes
- One-time use enforcement

**Complexity:** Small

---

### Story 2.4: Implement JWT Generation and Validation

As a developer,
I want to implement JWT creation and validation with refresh tokens,
So that authenticated API requests can be authorized.

**Acceptance Criteria:**

**Given** the pairing logic from Story 2.3  
**When** I implement `src/server/auth.rs`:
- `generate_jwt(device_id: &str, secret: &[u8])` -> `Result<String>` with 1-hour expiry
- `generate_refresh_token(device_id: &str, secret: &[u8])` -> `Result<String>` with 7-day expiry
- `validate_jwt(token: &str, secret: &[u8])` -> `Result<Claims>` checking signature + expiry
- `refresh_jwt(refresh_token: &str, secret: &[u8])` -> `Result<(String, String)>` returns new JWT + new refresh token
- Uses `jsonwebtoken` crate with HS256 algorithm

**Then** JWT generation succeeds with correct claims:
- `sub` (subject): device_id
- `exp` (expiry): current_time + 1 hour
- `iat` (issued at): current_time

**And** validation succeeds for valid tokens  
**And** validation fails for:
- Expired tokens (> 1 hour old)
- Invalid signature
- Tampered payload

**And** refresh token flow:
- Validates old refresh token
- Generates new JWT (1 hour)
- Generates new refresh token (7 days)
- Invalidates old refresh token (single-use)

**And** unit tests verify all validation scenarios  
**And** secrets are zeroized after use

**Complexity:** Medium

---

### Story 2.5: Implement Pairing API Endpoint (POST /api/webpush/pair)

As a developer,
I want to implement the pairing API endpoint,
So that browsers can complete OTP pairing and receive JWT + E2E keys.

**Acceptance Criteria:**

**Given** OTP validation (Story 2.3), JWT generation (Story 2.4), and crypto (Story 2.1-2.2)  
**When** I implement POST `/api/webpush/pair` in `src/server/api.rs`:

**Request:**
```json
{
  "otp": "123456",
  "browser_e2e_public_key": "base64-encoded-32-bytes",
  "device_name": "Chrome on MacBook Pro"
}
```

**Response (success):**
```json
{
  "jwt": "eyJ...",
  "refresh_token": "eyJ...",
  "server_e2e_public_key": "base64-encoded-32-bytes",
  "pairing_id": "uuid-v4"
}
```

**Then** the endpoint validates OTP using constant-time comparison  
**And** generates server X25519 key pair  
**And** stores pairing in database:
- `id`: UUID v4
- `device_name`: from request
- `jwt_secret`: random 32 bytes
- `e2e_pubkey`: browser's public key (decoded from base64)
- `paired_at`: current timestamp

**And** stores server private key in `keys` table:
- `key_id`: UUID v4
- `key_type`: "e2e_private"
- `key_data`: server's private key (32 bytes)
- `active`: 1

**And** returns JWT + refresh token signed with `jwt_secret`  
**And** returns server's E2E public key (base64-encoded)

**And** error handling:
- Invalid OTP -> 401 `{"code": "INVALID_OTP", "message": "Invalid OTP. Please check the code."}`
- Expired OTP -> 401 `{"code": "OTP_EXPIRED", "message": "OTP expired. Run 'zeroclaw channel bind-webpush' again."}`
- Invalid key format -> 400 `{"code": "INVALID_KEY", "message": "Invalid public key format."}`

**And** integration test verifies full pairing flow  
**And** no sensitive data logged

**Complexity:** Large

---

### Story 2.6: Implement Refresh Token Endpoint (POST /api/auth/refresh)

As a developer,
I want to implement the JWT refresh endpoint,
So that expired access tokens can be renewed without re-pairing.

**Acceptance Criteria:**

**Given** JWT validation from Story 2.4  
**When** I implement POST `/api/auth/refresh`:

**Request:**
```json
{
  "refresh_token": "eyJ..."
}
```

**Response (success):**
```json
{
  "jwt": "eyJ...",
  "refresh_token": "eyJ...",
  "expires_in": 3600
}
```

**Then** the endpoint validates refresh token signature and expiry  
**And** marks old refresh token as used (store hash in database to prevent reuse)  
**And** generates new JWT (1 hour expiry)  
**And** generates new refresh token (7 day expiry)  
**And** returns both tokens

**And** error handling:
- Invalid refresh token -> 401 `{"code": "INVALID_REFRESH_TOKEN"}`
- Expired refresh token -> 401 `{"code": "REFRESH_TOKEN_EXPIRED"}`
- Already used refresh token -> 401 `{"code": "REFRESH_TOKEN_REUSED"}`

**And** database stores used refresh token hashes with expiry cleanup  
**And** unit tests verify token rotation and single-use enforcement

**Complexity:** Medium

---

### Story 2.7: Implement Pairing UI Component (Frontend)

As a user,
I want to enter the OTP from my terminal into the dashboard,
So that I can pair my browser with the ZeroClaw Gateway.

**Acceptance Criteria:**

**Given** the pairing API from Story 2.5  
**When** I implement `src/components/auth_gate.rs` with pairing form:
- 6-digit OTP input field (numeric only, auto-focus)
- "Pair" button (disabled until 6 digits entered)
- Loading state during API call
- Error message display area

**Then** the component:
- Accepts only numeric input (0-9)
- Enables "Pair" button when exactly 6 digits entered
- Generates browser X25519 key pair (WASM crypto)
- Calls POST `/api/webpush/pair` with OTP + browser public key + device name
- Stores JWT + refresh token in WASM memory (Signal state, not localStorage)
- Stores server public key in WASM memory
- Stores browser private key in WASM memory (with Zeroize)

**And** on success:
- Transitions to main dashboard view
- Displays "Pairing successful" toast

**And** on error:
- Shows error message from API response
- Clears OTP input
- Allows retry

**And** UI uses TailwindCSS:
- Centered card layout
- Responsive (desktop + tablet)
- Clear instructions

**And** WASM unit tests verify:
- Key generation
- API call formatting
- State management

**Complexity:** Large

---

## Epic 3: Push Subscription Management

**Goal:** Enable browser push notification subscription registration and management with validation and re-subscription support.

**User Value:** Users can register and manage push subscriptions for receiving notifications.

---

### Story 3.1: Create Service Worker Bridge (sw.js)

As a developer,
I want to create the Service Worker JavaScript file,
So that push events can be received and forwarded to WASM.

**Acceptance Criteria:**

**Given** the project structure from Epic 1  
**When** I create `assets/sw.js` adapted from `../web-push/sdk/sw.js`:
- Listens for `push` events
- Shows generic notification: "🔒 New encrypted message" (NEVER decrypted content)
- Forwards E2E ciphertext via `postMessage` to all WASM clients
- Handles `notificationclick` to focus/open dashboard window

```javascript
self.addEventListener('push', (event) => {
  const payload = event.data ? event.data.json() : {};
  
  // Show generic notification (no plaintext)
  const options = {
    body: 'New encrypted message received',
    icon: '/favicon.ico',
    tag: 'zclaw-push',
    requireInteraction: true,
    data: { e2eCiphertext: payload.body }
  };
  
  event.waitUntil(
    Promise.all([
      self.registration.showNotification('🔒 ZeroClaw Dashboard', options),
      // Forward to WASM clients
      self.clients.matchAll({ type: 'window' }).then(clients => {
        clients.forEach(client => {
          client.postMessage({
            type: 'PUSH_RECEIVED',
            e2eCiphertext: payload.body,
            metadata: payload.metadata
          });
        });
      })
    ])
  );
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  event.waitUntil(
    self.clients.matchAll({ type: 'window' }).then(clients => {
      if (clients.length > 0) return clients[0].focus();
      return self.clients.openWindow('/');
    })
  );
});
```

**Then** Service Worker does NOT import any crypto libraries  
**And** Service Worker does NOT decrypt E2E content  
**And** Only generic text is shown in notification  
**And** E2E ciphertext is forwarded via postMessage  
**And** SW registers successfully in browser

**Complexity:** Medium

---

### Story 3.2: Implement Push Subscription Registration (WASM)

As a user,
I want the dashboard to request push permission and register a subscription,
So that I can receive push notifications.

**Acceptance Criteria:**

**Given** Service Worker from Story 3.1 and pairing success from Epic 2  
**When** I implement `src/hooks/use_push_subscription.rs`:
- Register Service Worker (`navigator.serviceWorker.register('/sw.js')`)
- Request notification permission (`Notification.requestPermission()`)
- Subscribe to push using VAPID public key from server
- Extract subscription JSON (endpoint, p256dh, auth keys)
- Call POST `/api/webpush/subscribe` with subscription data

**Then** after successful pairing:
- Browser shows "Allow notifications?" permission prompt
- User clicks "Allow"
- Service Worker registers successfully
- Push subscription is created with valid endpoint (HTTPS)
- Subscription sent to server API

**And** subscription JSON contains:
- `endpoint`: HTTPS URL from FCM/Mozilla Push/WNS/APNS
- `keys.p256dh`: Client public key (base64)
- `keys.auth`: Client auth secret (base64)

**And** error handling:
- Permission denied -> Show "Please enable notifications in browser settings"
- Service Worker registration failed -> Show "Service Worker error. Refresh page."
- Subscription failed -> Show "Subscription failed. Check network connection."

**And** WASM hook manages subscription state in Signal

**Complexity:** Large

---

### Story 3.3: Implement Subscribe API Endpoint (POST /api/webpush/subscribe)

As a developer,
I want to implement the subscription registration endpoint,
So that push subscriptions can be stored and validated.

**Acceptance Criteria:**

**Given** JWT authentication from Epic 2  
**When** I implement POST `/api/webpush/subscribe` in `src/server/api.rs`:

**Request (JWT required):**
```json
{
  "endpoint": "https://fcm.googleapis.com/fcm/send/...",
  "keys": {
    "p256dh": "base64-encoded-public-key",
    "auth": "base64-encoded-auth-secret"
  },
  "user_agent": "Mozilla/5.0 ..."
}
```

**Then** the endpoint:
- Validates JWT (from Authorization header)
- Validates endpoint is HTTPS
- Validates endpoint is from known push service:
  - `fcm.googleapis.com` (Firebase Cloud Messaging)
  - `updates.push.services.mozilla.com` (Mozilla Push)
  - `wns.windows.com` (Windows Push)
  - `web.push.apple.com` (Apple Push)
- Decodes p256dh and auth from base64 to bytes
- Stores in `subscriptions` table:
  - `id`: UUID v4
  - `endpoint`: validated endpoint
  - `p256dh`: decoded bytes
  - `auth`: decoded bytes
  - `created_at`: current timestamp
  - `user_agent`: from request
  - `active`: 1

**And** returns success:
```json
{
  "subscription_id": "uuid",
  "status": "active"
}
```

**And** error handling:
- No JWT -> 401 Unauthorized
- Invalid endpoint (HTTP) -> 400 `{"code": "INVALID_ENDPOINT", "message": "HTTPS required"}`
- Unknown push service -> 400 `{"code": "UNKNOWN_PUSH_SERVICE"}`
- Invalid base64 -> 400 `{"code": "INVALID_KEY_FORMAT"}`

**And** duplicate endpoints update `last_used` timestamp instead of creating new entry

**Complexity:** Medium

---

### Story 3.4: Implement Unsubscribe API Endpoint (POST /api/webpush/unsubscribe)

As a developer,
I want to implement the unsubscribe endpoint,
So that users can remove push subscriptions with audit trail.

**Acceptance Criteria:**

**Given** subscriptions from Story 3.3  
**When** I implement POST `/api/webpush/unsubscribe`:

**Request (JWT required):**
```json
{
  "subscription_id": "uuid"
}
```

**Then** the endpoint:
- Validates JWT
- Sets `active = 0` in `subscriptions` table (soft delete)
- Does NOT delete the row (maintains audit trail)
- Returns success

**And** error handling:
- Subscription not found -> 404
- Already inactive -> 200 (idempotent)

**Complexity:** Small

---

### Story 3.5: Implement Subscription Status Check & Re-subscription UI

As a user,
I want to see my subscription status and re-subscribe if expired,
So that I can maintain push notification capability.

**Acceptance Criteria:**

**Given** subscription API from Story 3.3  
**When** I implement `src/components/push_status.rs`:
- Displays subscription status indicator:
  - ✅ "Active" (green) - subscription valid
  - ⚠️ "Expired" (yellow) - 410 Gone received
  - ❌ "Not subscribed" (red) - no subscription

**Then** the component:
- Checks subscription status on dashboard load
- Detects expired subscriptions (from API error codes)
- Shows "Re-subscribe" button when expired
- Clicking "Re-subscribe" repeats permission + subscription flow

**And** expired subscription detection:
- Server receives 410 Gone from push service
- Marks subscription `active = 0` in database
- Next dashboard load shows "Expired" status

**And** UI displays:
- Current endpoint (truncated)
- Subscription creation date
- Last successful push timestamp

**Complexity:** Medium

---

## Epic 4: Encrypted Notification Delivery (Server-Side)

**Goal:** Enable secure notification sending from ZeroClaw agents/tasks with dual-layer encryption and category support.

**User Value:** ZeroClaw agents and scheduled tasks can send encrypted notifications securely.

---

### Story 4.1: Implement WebPushChannel Trait (ZeroClaw Integration)

As a developer,
I want to implement the ZeroClaw Channel trait for WebPush,
So that ZeroClaw agents can send notifications via this channel.

**Acceptance Criteria:**

**Given** the crypto module from Epic 2 and database from Epic 1  
**When** I implement `src/webpush/channel.rs`:

```rust
pub struct WebPushChannel {
    db: Arc<Database>,
    push_service: Arc<PushService>, // from web-push-core
}

impl Channel for WebPushChannel {
    async fn send(&self, message: SendMessage) -> Result<(), ChannelError> {
        // Implementation in next stories
    }
    
    fn name(&self) -> &str {
        "webpush"
    }
}
```

**Then** the trait implementation compiles  
**And** integrates with `web-push-core::PushService`  
**And** follows ZeroClaw Channel interface

**Complexity:** Small

---

### Story 4.2: Implement E2E Encryption Wrapper for Notifications

As a developer,
I want to encrypt notification content before sending to web-push-core,
So that Layer 2 E2E encryption is applied.

**Acceptance Criteria:**

**Given** crypto module from Epic 2 and WebPushChannel from Story 4.1  
**When** I implement `src/webpush/e2e_wrapper.rs`:
- `encrypt_notification(content: &str, recipient_pubkey: &PublicKey, my_privkey: &PrivateKey)` -> `Result<Vec<u8>>`
- Derives X25519 shared secret
- Encrypts with XChaCha20-Poly1305
- Returns `nonce (24 bytes) || ciphertext`

**Then** encryption produces combined payload:
- First 24 bytes: nonce
- Remaining bytes: authenticated ciphertext
- Total size: 24 + plaintext_len + 16 (auth tag)

**And** unit tests verify:
- Encryption roundtrip
- Nonce extraction
- Wrong key fails decryption

**Complexity:** Small

---

### Story 4.3: Implement Notification Send Logic with web-push-core Integration

As a developer,
I want to send encrypted notifications via web-push-core PushService,
So that dual-layer encryption is applied (Layer 2 E2E + Layer 1 RFC 8291).

**Acceptance Criteria:**

**Given** E2E wrapper from Story 4.2 and subscriptions from Epic 3  
**When** I implement the `send()` method in `WebPushChannel`:

1. Load recipient's E2E public key from database (`pairing` table)
2. Load server's E2E private key from database (`keys` table where `key_type = 'e2e_private'` and `active = 1`)
3. Encrypt message content with Layer 2 (Story 4.2)
4. Load active subscriptions for user from database
5. For each subscription:
   - Build `web_push_core::SendRequest`:
     ```rust
     SendRequest {
         subscription: PushSubscription {
             endpoint: subscription.endpoint,
             keys: SubscriptionKeys {
                 p256dh: subscription.p256dh,
                 auth: subscription.auth,
             }
         },
         notification: NotificationPayload {
             title: "🔒",
             body: base64::encode(&e2e_ciphertext),
             metadata: json!({
                 "category": message.category,
                 "source": message.source,
             }),
         },
         ttl: Some(86400), // 24 hours
         urgency: None,
     }
     ```
   - Call `push_service.send(&request, &vapid_pem, &contact).await`
   - Handle response codes:
     - 201 Created -> Success, update `last_used` timestamp
     - 404 Not Found -> Log error
     - 410 Gone -> Mark subscription `active = 0`
     - 429 Rate Limited -> Retry with exponential backoff (3 attempts)

**Then** the method:
- Applies Layer 2 E2E encryption (XChaCha20)
- Delegates to web-push-core for Layer 1 (RFC 8291 AES-128-GCM)
- Handles all response codes appropriately
- Logs send attempts (via web-push-core Database audit log)

**And** error handling:
- No active subscription -> Return error
- Key not found -> Return error
- Encryption failed -> Return error
- All push services failed -> Return aggregated error

**And** integration test sends test notification end-to-end

**Complexity:** Large

---

### Story 4.4: Implement Category and Trigger Type Support

As a developer,
I want to support 4 data categories and 3 trigger types,
So that notifications can be differentiated by content type and source.

**Acceptance Criteria:**

**Given** the send logic from Story 4.3  
**When** I extend `SendMessage` type in `src/types/notification.rs`:

```rust
#[derive(Serialize, Deserialize)]
pub struct SendMessage {
    pub content: String,
    pub category: NotificationCategory,
    pub source: TriggerSource,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
pub enum NotificationCategory {
    Financial,
    Credential,
    AiResponse,
    Personal,
}

#[derive(Serialize, Deserialize)]
pub enum TriggerSource {
    AiAgent { agent_name: String },
    Scheduled { task_name: String },
    Manual { user: String },
}
```

**Then** all send operations include category and source  
**And** metadata is encrypted within E2E payload  
**And** category is included in push notification metadata (not E2E encrypted, used for routing)

**And** validation ensures:
- Category is one of 4 valid values
- Source is one of 3 valid types
- Content is non-empty

**Complexity:** Small

---

### Story 4.5: Implement Key Rotation Endpoint (POST /api/webpush/keys/rotate)

As a developer,
I want to implement manual E2E key rotation,
So that users can refresh encryption keys periodically or after suspected compromise.

**Acceptance Criteria:**

**Given** the key management from Epic 2  
**When** I implement POST `/api/webpush/keys/rotate` (JWT required):

**Request:**
```json
{
  "new_browser_public_key": "base64-encoded-32-bytes"
}
```

**Then** the endpoint:
1. Validates JWT
2. Marks old server private key as `active = 0` (keep for audit)
3. Generates new server X25519 key pair
4. Stores new private key in `keys` table with `active = 1`
5. Updates `pairing` table with new browser public key
6. Returns new server public key

**Response:**
```json
{
  "server_public_key": "base64-encoded-32-bytes",
  "rotated_at": "2026-02-23T12:34:56Z"
}
```

**And** after rotation:
- Old keys remain in database (`active = 0`)
- New keys are used for all future encryptions
- Old encrypted notifications cannot be decrypted (by design)

**And** error handling:
- Invalid key format -> 400
- Database error -> 500

**Complexity:** Medium

---

### Story 4.6: Implement Test Notification Endpoint (POST /api/webpush/test)

As a user,
I want to send a test notification to verify my subscription,
So that I can confirm push is working correctly.

**Acceptance Criteria:**

**Given** the send logic from Story 4.3  
**When** I implement POST `/api/webpush/test` (JWT required):

**Request:** Empty body (uses JWT for auth)

**Then** the endpoint:
- Validates JWT
- Sends test notification via WebPushChannel:
  ```json
  {
    "content": "Push subscription is working ✓",
    "category": "Personal",
    "source": { "Manual": { "user": "test" } }
  }
  ```
- Returns success with delivery status

**Response:**
```json
{
  "sent": true,
  "delivered_at": "2026-02-23T12:34:56Z",
  "latency_ms": 234
}
```

**And** user receives notification in browser within 5 seconds  
**And** error handling returns specific messages

**Complexity:** Small

---

### Story 4.7: Implement VAPID Key Management Integration

As a developer,
I want to integrate VAPID key management from web-push-core,
So that push requests are properly authenticated.

**Acceptance Criteria:**

**Given** web-push-core Database from `../web-push`  
**When** I configure WebPushChannel initialization:
- Load VAPID private key from web-push-core Database (or generate if missing)
- Store VAPID public key for client subscription
- Use VAPID key for all push requests

**Then** VAPID authentication is applied to all push HTTP requests  
**And** VAPID keys are persisted in web-push-core Database  
**And** contact email configured for VAPID subject

**Complexity:** Small

---

## Epic 5: Secure Notification Reception & Decryption (Client-Side)

**Goal:** Enable secure notification reception, E2E decryption in WASM, and category-differentiated display.

**User Value:** Users can securely view decrypted notifications with appropriate UI for each category.

---

### Story 5.1: Implement Service Worker Message Listener Hook (WASM)

As a developer,
I want to create a WASM hook that listens for Service Worker postMessage events,
So that E2E ciphertext can be received from the Service Worker.

**Acceptance Criteria:**

**Given** Service Worker from Epic 3 Story 3.1  
**When** I implement `src/hooks/use_push_listener.rs`:

```rust
pub fn use_push_listener() -> Signal<Option<Vec<u8>>> {
    let ciphertext = use_signal(|| None);
    
    use_effect(move || {
        let navigator = web_sys::window().unwrap().navigator();
        let sw = navigator.service_worker();
        
        let closure = Closure::wrap(Box::new(move |event: MessageEvent| {
            let data = event.data();
            // Extract e2eCiphertext from message
            if let Some(payload) = extract_ciphertext(&data) {
                ciphertext.set(Some(payload));
            }
        }) as Box<dyn FnMut(MessageEvent)>);
        
        sw.set_onmessage(Some(closure.as_ref().unchecked_ref()));
        closure.forget();
    });
    
    ciphertext
}
```

**Then** the hook:
- Registers message event listener on Service Worker
- Extracts E2E ciphertext from postMessage data
- Updates Signal state when new message arrives
- Persists listener across component re-renders

**And** WASM unit tests verify message handling

**Complexity:** Medium

---

### Story 5.2: Implement E2E Decryption Hook (WASM)

As a developer,
I want to create a hook that decrypts E2E ciphertext in WASM,
So that notification content can be securely decrypted in the browser.

**Acceptance Criteria:**

**Given** crypto module from Epic 2 (compiled for WASM) and push listener from Story 5.1  
**When** I implement `src/hooks/use_decrypt.rs`:

```rust
pub fn use_decrypt(ciphertext: Signal<Option<Vec<u8>>>) -> Signal<Option<DecryptedNotification>> {
    let decrypted = use_signal(|| None);
    
    use_effect(move || {
        if let Some(ct) = ciphertext.read().as_ref() {
            // Load keys from WASM memory (stored during pairing)
            let my_private_key = load_browser_private_key();
            let server_public_key = load_server_public_key();
            
            // Derive shared secret
            let shared_secret = derive_shared_secret(&my_private_key, &server_public_key);
            
            // Extract nonce (first 24 bytes) and ciphertext (remaining)
            let nonce = &ct[..24];
            let ciphertext_bytes = &ct[24..];
            
            // Decrypt with XChaCha20-Poly1305
            match decrypt(ciphertext_bytes, nonce, &shared_secret) {
                Ok(plaintext) => {
                    let notification = parse_notification(&plaintext);
                    decrypted.set(Some(notification));
                    // Zeroize plaintext after parsing
                    zeroize_vec(plaintext);
                },
                Err(e) => {
                    log_error("Decryption failed", e);
                    decrypted.set(None);
                }
            }
        }
    });
    
    decrypted
}
```

**Then** the hook:
- Derives X25519 shared secret in WASM
- Decrypts using XChaCha20-Poly1305
- Parses JSON notification from plaintext
- Zeroizes plaintext immediately after parsing
- Returns `DecryptedNotification` with category, content, timestamp

**And** error handling:
- Decryption failure -> Show "Unable to decrypt. Key may have rotated."
- Invalid JSON -> Show "Malformed notification"

**And** WASM unit tests verify decryption roundtrip

**Complexity:** Large

---

### Story 5.3: Implement In-Memory Notification List Component

As a developer,
I want to create a notification list component that displays decrypted notifications,
So that users can view received messages in the current session.

**Acceptance Criteria:**

**Given** decryption hook from Story 5.2  
**When** I implement `src/components/notification_list.rs`:
- Maintains in-memory Signal<Vec<DecryptedNotification>> (not persisted)
- Displays notifications newest-first
- Each notification shows:
  - Category badge (icon + color)
  - Title or default based on category
  - Body (plaintext for visible categories, "Click to reveal" for credential)
  - Timestamp (relative: "2 minutes ago")

**Then** the component:
- Adds new notifications to top of list
- Clears list on page refresh (in-memory only, MVP scope)
- Renders empty state: "No notifications yet. Send a test from Settings."

**And** uses TailwindCSS for styling:
- Scrollable container
- Card layout for each notification
- Responsive grid

**Complexity:** Medium

---

### Story 5.4: Implement Category-Differentiated Notification Card

As a user,
I want to see notifications with different styling based on category,
So that I can quickly identify the type of content.

**Acceptance Criteria:**

**Given** notification list from Story 5.3  
**When** I implement `src/components/notification_card.rs`:

**Category-Specific Rendering:**

| Category | Badge | Color | Border | Title Default | Body Display |
|----------|-------|-------|--------|---------------|--------------|
| Financial | ₿ | Yellow (#FCD34D) | Yellow left border | "Financial Alert" | Visible plaintext |
| Credential | 🔑 | Red (#F87171) | Red left border | "Credential Notification" | Hidden (reveal button) |
| AiResponse | 🤖 | Blue (#60A5FA) | Blue left border | "AI Agent Response" | Visible plaintext |
| Personal | 👤 | Gray (#9CA3AF) | Gray left border | "Personal Message" | Visible plaintext |

**Then** each card renders:
- Category badge with appropriate icon and color
- Colored left border (4px width)
- Title (from notification or default)
- Body (based on category visibility rules)
- Timestamp in gray text

**And** all cards use TailwindCSS utility classes  
**And** hover state shows subtle background color change

**Complexity:** Medium

---

### Story 5.5: Implement Credential Auto-Hide with Reveal Button

As a user,
I want credential notifications to be hidden by default with a reveal button,
So that sensitive credentials are protected from shoulder surfing.

**Acceptance Criteria:**

**Given** notification card from Story 5.4  
**When** a notification has `category = Credential`:

**Initial state:**
- Body shows "Click to reveal" button (not plaintext)
- Content is rendered but hidden via CSS

**User clicks "Reveal":**
- Content displays in monospace font
- Button changes to "Hide"
- Auto-hide timer starts (10 seconds)

**After 10 seconds OR user clicks "Hide":**
- Content hidden again
- Button shows "Click to reveal"

**Then** the component:
- Uses state Signal for reveal status
- Implements 10-second auto-hide with `use_future` + `tokio::time::sleep`
- Zeroizes content from memory when hidden (if possible in WASM)

**And** UI provides clear visual feedback:
- Reveal button: Primary color
- Hide button: Secondary color
- Countdown indicator (optional): "Auto-hide in 8s..."

**Complexity:** Medium

---

### Story 5.6: Implement Notification Click Handler

As a user,
I want clicking a notification to focus the dashboard window,
So that I can view the decrypted content immediately.

**Acceptance Criteria:**

**Given** Service Worker from Epic 3 Story 3.1  
**When** user clicks a browser notification:

**Then** the Service Worker `notificationclick` event:
- Closes the notification
- Searches for open dashboard windows
- If window exists: Focuses the window
- If no window: Opens new window at `/`

**And** WASM dashboard:
- Receives focus
- Scrolls to newest notification (if needed)

**Complexity:** Small

---

## Epic 6: User Interface & Error Handling

**Goal:** Provide complete user interface for all dashboard features with comprehensive error handling and actionable messages.

**User Value:** Users can manage all dashboard features through an intuitive UI and receive helpful error guidance.

---

### Story 6.1: Implement Main Dashboard Layout Component

As a user,
I want to see a main dashboard view after pairing,
So that I can access all features from one place.

**Acceptance Criteria:**

**Given** successful pairing from Epic 2  
**When** I implement `src/components/dashboard.rs`:

**Layout:**
- **Header Bar:**
  - Logo/Title: "🔒 ZeroClaw Dashboard"
  - Push status indicator (from Epic 3 Story 3.5)
  - Settings icon (link to Settings page)
  
- **Main Content:**
  - Notification list (from Epic 5 Story 5.3)
  - Empty state when no notifications

**Then** the dashboard:
- Uses responsive layout (TailwindCSS grid/flex)
- Header is sticky (stays visible on scroll)
- Main content is scrollable
- Settings link navigates to `/settings` route

**And** routing configured with Dioxus Router:
- `/` -> Dashboard (authenticated only)
- `/settings` -> Settings page
- Unauthenticated -> Pairing form

**Complexity:** Medium

---

### Story 6.2: Implement Settings Page with Three Sections

As a user,
I want to access settings for subscription, security, and testing,
So that I can manage my dashboard configuration.

**Acceptance Criteria:**

**Given** dashboard from Story 6.1  
**When** I implement `src/components/settings.rs`:

**Page Layout:**
- Back button (return to dashboard)
- Three vertical sections:

**Section 1: Subscription Manager**
- Current subscription status
- Endpoint display (truncated with tooltip)
- Created date
- Last used timestamp
- Actions:
  - "Re-subscribe" button (if expired)
  - "Unsubscribe" button (if active)

**Section 2: Security Panel**
- Current E2E key info:
  - Key ID (first 8 chars of UUID)
  - Created date
  - Status: "Active"
- "Rotate Encryption Keys" button
  - Opens confirmation dialog
  - Warning: "Old notifications will not be decryptable"
  - Confirm/Cancel buttons

**Section 3: Test Notification**
- Description: "Send a test notification to verify push subscription"
- "Send Test" button
- Result message area (success/error)

**Then** the page:
- Uses card layout for each section
- Sections stacked vertically on mobile, grid on desktop
- All buttons use consistent styling
- Result messages display inline (green for success, red for error)

**Complexity:** Large

---

### Story 6.3: Implement Key Rotation UI Flow

As a user,
I want to rotate my encryption keys via the UI,
So that I can refresh keys periodically for security.

**Acceptance Criteria:**

**Given** Settings page from Story 6.2  
**When** user clicks "Rotate Encryption Keys":

1. Show confirmation modal:
   - Title: "Rotate Encryption Keys?"
   - Warning: "This will generate new encryption keys. Old notifications will not be decryptable. Continue?"
   - Buttons: "Confirm" (primary), "Cancel" (secondary)

2. User clicks "Confirm":
   - Generate new browser X25519 key pair (WASM)
   - Call POST `/api/webpush/keys/rotate` with new public key
   - Store new browser private key in WASM memory
   - Store new server public key in WASM memory
   - Clear old keys from memory (zeroize)

3. Show success:
   - Message: "Key rotation successful. New notifications will use new keys."
   - Update key info display with new key ID and timestamp

**Then** subsequent notifications:
- Use new keys for encryption/decryption
- Old notifications in memory are lost (acceptable for MVP)

**And** error handling:
- Network error -> "Key rotation failed. Please try again."
- Server error -> "Server error during key rotation. Contact support."

**Complexity:** Medium

---

### Story 6.4: Implement Test Notification UI Flow

As a user,
I want to send a test notification from the UI,
So that I can verify my push subscription is working.

**Acceptance Criteria:**

**Given** Settings page from Story 6.2  
**When** user clicks "Send Test" button:

1. Button shows loading state ("Sending...")
2. Call POST `/api/webpush/test`
3. Wait for notification to arrive (listen for push event)
4. Show result based on outcome

**Success:**
- Green message: "Test notification delivered successfully ✓"
- Show latency: "Delivered in 1.2 seconds"

**Failure:**
- Red message with specific error:
  - Network error: "Failed to send. Check network connection."
  - Subscription expired: "Subscription expired. Please re-subscribe."
  - Decryption failed: "Received but decryption failed. Try key rotation."

**Then** the test:
- Arrives as a real push notification (via Service Worker)
- Decrypts correctly
- Displays in notification list with "Personal" category
- Measures end-to-end latency (send API call to decrypted display)

**Complexity:** Medium

---

### Story 6.5: Implement Comprehensive Error Message System

As a developer,
I want to implement specific, actionable error messages for all scenarios,
So that users receive helpful guidance when issues occur.

**Acceptance Criteria:**

**Given** all API endpoints and UI components  
**When** I create `src/types/errors.rs` with error mapping:

**Error Scenarios (10+ required):**

| Scenario | Code | User Message | Fix Suggestion |
|----------|------|--------------|----------------|
| Invalid OTP | `INVALID_OTP` | "Invalid OTP. Please check the code in your terminal." | Re-enter OTP carefully |
| Expired OTP | `OTP_EXPIRED` | "OTP expired. Please run 'zeroclaw channel bind-webpush' again." | Generate new OTP |
| Push permission denied | `PERMISSION_DENIED` | "Push permission denied. Please allow notifications in browser settings and refresh." | Browser settings instructions |
| Subscription expired | `SUBSCRIPTION_EXPIRED` | "Subscription expired. Please re-pair the dashboard." | Click "Re-subscribe" button |
| Decryption failure | `DECRYPTION_FAILED` | "Unable to decrypt message. E2E key may have rotated. Please re-pair or refresh." | Try key rotation |
| Network error (send) | `NETWORK_ERROR` | "Failed to send notification. Check network connection." | Verify network, retry |
| Network error (receive) | `CONNECTION_LOST` | "Connection lost. Retrying..." | Auto-reconnect attempt |
| Key rotation failure | `KEY_ROTATION_FAILED` | "Failed to rotate keys. Please try again or contact support." | Retry or support |
| JWT expired | `JWT_EXPIRED` | "Session expired. Please re-pair the dashboard." | Redirect to pairing form |
| JWT invalid | `JWT_INVALID` | "Authentication failed. Please re-pair the dashboard." | Clear JWT, redirect |
| Database locked | `DB_BUSY` | "Database is busy. Please try again." | Retry with backoff |
| VAPID key missing | `VAPID_ERROR` | "Push service configuration error. Please contact administrator." | Server-side check |

**Then** all error responses use standard format:
```json
{
  "code": "MACHINE_READABLE_CODE",
  "message": "Human-readable message",
  "retry_after": null | u64,
  "fix_suggestion": "Step-by-step fix guidance"
}
```

**And** WASM error display component:
- Shows error message prominently
- Displays fix suggestion in smaller text
- Provides action button when applicable (e.g., "Re-pair", "Retry")
- Uses red background for errors, yellow for warnings

**And** all errors are logged (without sensitive data) for debugging

**Complexity:** Medium

---

### Story 6.6: Implement Health Check Endpoint (GET /api/health)

As a developer,
I want to implement a health check endpoint,
So that system monitoring can verify the dashboard is running.

**Acceptance Criteria:**

**Given** the Axum server from Epic 1  
**When** I implement GET `/api/health`:

**Response (200 OK):**
```json
{
  "status": "healthy",
  "version": "1.0.0-mvp",
  "uptime_seconds": 12345,
  "database": "connected",
  "push_service": "available"
}
```

**Then** the endpoint:
- Requires NO authentication
- Checks database connection (ping)
- Checks web-push-core availability
- Returns 200 if all checks pass
- Returns 503 if any critical component unhealthy

**And** unhealthy response (503 Service Unavailable):
```json
{
  "status": "unhealthy",
  "reason": "database_unreachable"
}
```

**Complexity:** Small

---

### Story 6.7: Implement Responsive Design & TailwindCSS Styling

As a user,
I want the dashboard to work well on desktop and tablet,
So that I can access it from different devices.

**Acceptance Criteria:**

**Given** all UI components from Epic 6  
**When** I apply responsive design with TailwindCSS:

**Breakpoints:**
- Mobile: < 768px (acceptable degradation for MVP)
- Tablet: 768px - 1024px (full support)
- Desktop: ≥ 1024px (full support)

**Responsive behaviors:**
- Dashboard layout:
  - Desktop: Sidebar + main content
  - Tablet: Full-width with top navigation
  
- Notification cards:
  - Desktop: 2-column grid
  - Tablet: Single column

- Settings page:
  - Desktop: 3 sections side-by-side
  - Tablet: 3 sections stacked vertically

**Then** all components:
- Use TailwindCSS utility classes only (no custom CSS)
- Responsive spacing (p-4 sm:p-6 lg:p-8)
- Responsive text sizes (text-sm md:text-base lg:text-lg)
- Touch-friendly buttons on tablet (min 44px tap target)

**And** consistent design system:
- Primary color: Blue (#3B82F6)
- Success: Green (#10B981)
- Warning: Yellow (#F59E0B)
- Error: Red (#EF4444)
- Gray scale: Tailwind default

**And** dark mode: Deferred to post-MVP (light mode only for MVP)

**Complexity:** Medium

---

### Story 6.8: Implement Authentication State Management

As a developer,
I want to manage authentication state globally in WASM,
So that JWT expiry and refresh are handled automatically.

**Acceptance Criteria:**

**Given** JWT from Epic 2 and refresh endpoint  
**When** I implement `src/hooks/use_auth.rs`:

```rust
pub fn use_auth() -> AuthState {
    let jwt = use_signal(|| None::<String>);
    let refresh_token = use_signal(|| None::<String>);
    let is_authenticated = use_signal(|| false);
    
    // Auto-refresh JWT before expiry
    use_effect(move || {
        if let Some(token) = jwt.read().as_ref() {
            let expiry = extract_jwt_expiry(token);
            let refresh_at = expiry - 300; // 5 minutes before expiry
            
            spawn(async move {
                sleep_until(refresh_at).await;
                refresh_jwt(refresh_token.read().clone()).await;
            });
        }
    });
    
    AuthState { jwt, refresh_token, is_authenticated }
}
```

**Then** the hook:
- Stores JWT and refresh token in WASM memory (Signal state)
- Never uses localStorage (memory-only)
- Auto-refreshes JWT 5 minutes before expiry
- Redirects to pairing form if refresh fails
- Clears tokens on logout

**And** all API calls use JWT from this global state  
**And** 401 responses trigger automatic refresh attempt

**Complexity:** Medium

---

## Implementation Summary

### Epic Story Count & Complexity Breakdown

| Epic | Stories | Small | Medium | Large | Total Complexity |
|------|---------|-------|--------|-------|------------------|
| Epic 1: Project Foundation & Infrastructure | 5 | 0 | 3 | 2 | ~12 points |
| Epic 2: Secure Pairing & Authentication | 7 | 1 | 4 | 2 | ~16 points |
| Epic 3: Push Subscription Management | 5 | 1 | 3 | 1 | ~11 points |
| Epic 4: Encrypted Notification Delivery | 7 | 4 | 2 | 1 | ~13 points |
| Epic 5: Secure Notification Reception & Decryption | 6 | 1 | 4 | 1 | ~13 points |
| Epic 6: User Interface & Error Handling | 8 | 1 | 6 | 1 | ~16 points |
| Epic 7: Workflow Visualization Library | 4 | 1 | 2 | 1 | ~8 points |
| **Total** | **42** | **9** | **24** | **9** | **~89 points** |

**Complexity Scale:**
- Small (S): 1 point - 1-2 hours implementation
- Medium (M): 2 points - 3-6 hours implementation  
- Large (L): 3 points - 6-12 hours implementation

**Estimated Total Implementation Time:** 89-178 hours (11-22 working days for single developer)

---

### Dependencies & Implementation Order

**Sequential Epic Order (with rationale):**

1. **Epic 1** → Establishes all infrastructure, required by all other epics
2. **Epic 2** → Provides authentication & key exchange, required by Epics 3-6
3. **Epic 3** → Enables push subscriptions, required by Epics 4-5
4. **Epic 4** → Server-side send capability, required by Epic 5 for testing
5. **Epic 5** → Client-side receive & decrypt, completes push flow
6. **Epic 6** → UI polish & error handling, integrates all previous epics
7. **Epic 7** → Workflow visualization library (independent, can be developed in parallel with Epics 2-6)

**Story Dependencies (cross-epic):**

- Epic 2 Stories require Epic 1 Story 1.3 (database)
- Epic 3 Stories require Epic 2 Story 2.7 (authentication)
- Epic 4 Stories require Epic 2 Stories 2.1-2.2 (crypto) and Epic 3 Story 3.3 (subscriptions)
- Epic 5 Stories require Epic 3 Story 3.1 (Service Worker) and Epic 4 Stories (send capability)
- Epic 6 Stories require all previous epics (integration)

---

### Testing Strategy

**Per-Epic Testing:**

- **Epic 1:** Integration test for database creation, schema validation
- **Epic 2:** Unit tests for crypto (100% coverage), integration test for pairing flow
- **Epic 3:** WASM test for Service Worker registration, integration test for subscription
- **Epic 4:** Unit tests for encryption, integration test for end-to-end send
- **Epic 5:** Unit tests for decryption, WASM test for postMessage handling
- **Epic 6:** E2E tests for complete user flows, visual regression tests

**Final Integration Test (spans all epics):**
1. Initialize project → Run app
2. Generate OTP → Pair browser → Receive JWT
3. Request permission → Register subscription → Store in DB
4. Send test notification → E2E encrypt → Push via web-push-core
5. Receive in Service Worker → Forward to WASM → Decrypt → Display
6. Rotate keys → Send again → Verify new keys work
7. Verify all error scenarios with specific messages

---

### Security Validation Checklist

**Post-Implementation Security Audit:**

- [ ] No plaintext in logs (search codebase for sensitive data logging)
- [ ] No plaintext in push service payloads (intercept network traffic)
- [ ] No plaintext in Service Worker (inspect sw.js, no crypto imports)
- [ ] All keys implement Zeroize + ZeroizeOnDrop (code review)
- [ ] Constant-time comparison for OTP/tokens (verify `ring::constant_time` usage)
- [ ] Database encrypted with SQLCipher (verify PRAGMA key)
- [ ] JWT validation complete (signature, expiry, format)
- [ ] HTTPS enforced (no HTTP fallback)
- [ ] Input validation on all endpoints (test with malformed inputs)
- [ ] Memory zeroization after decrypt (manual inspection + testing)

**Security Test Scenarios:**
1. Intercept push notification → Verify only ciphertext visible
2. Inspect browser DevTools Network → Verify no plaintext in requests
3. Dump Service Worker scope → Verify no sensitive data stored
4. Timing attack on OTP → Verify constant-time comparison
5. Key rotation → Verify old messages undecryptable
6. Invalid JWT → Verify rejection with 401
7. Expired subscription → Verify soft-delete (audit trail)

---

### Performance Targets & Validation

**Performance Requirements (from NFRs):**

| Metric | Target | Measurement Method | Validation Story |
|--------|--------|-------------------|------------------|
| E2E notification latency | < 5 seconds | Timestamp send() call to decrypted display | Epic 5 Story 5.2 |
| Dashboard load time | < 2 seconds | Lighthouse performance audit | Epic 6 Story 6.7 |
| Decryption latency | < 100ms | WASM benchmark in browser | Epic 5 Story 5.2 |
| DB query latency | < 50ms | SQLite query profiling | Epic 1 Story 1.3 |
| Throughput | 10 notifications/min | Load test with sustained send rate | Epic 4 Story 4.3 |

**Performance Testing Plan:**
- Measure baseline after Epic 5 completion
- Optimize if targets not met before Epic 6
- Include performance tests in CI/CD (future)

---

### Risk Mitigation

**Identified Risks & Mitigation Stories:**

| Risk | Likelihood | Impact | Mitigation | Covered in Story |
|------|-----------|--------|-----------|------------------|
| Browser push service outage | Medium | High | Graceful degradation, retry logic | Epic 4 Story 4.3 |
| Database corruption | Low | High | SQLite WAL mode, integrity checks | Epic 1 Story 1.3 |
| Key compromise | Low | Critical | Key rotation feature, audit trail | Epic 4 Story 4.5 |
| Service Worker registration fails | Medium | High | Clear error messages, retry button | Epic 3 Story 3.2 |
| Push subscription expires | Medium | Medium | Auto-detect, prompt re-subscribe | Epic 3 Story 3.5 |
| JWT refresh fails | Low | Medium | Redirect to pairing, clear state | Epic 6 Story 6.8 |

---

### Epic 7: Workflow Visualization Library

**Goal:** Provide a feature-gated Rust library crate (`workflow-viz`) for interactive charts, node-based workflow editing, and workflow-engine integration using egui.

**User Value:** Developers and users can visually design, inspect, and modify workflows with an interactive node graph editor, and view data through line/bar/scatter charts — all within a native egui application.

**FRs Covered:** None (new capability, independent of WebPush dashboard MVP)

**Key Technologies:**
- egui 0.33, egui_plot 0.34, egui-snarl 0.9, eframe 0.33
- Cargo feature flags: `charts`, `node-editor`, `workflow-integration`, `app`, `serde`, `full`

---

### Story 7.1: Create workflow-viz Crate with Feature Flags ✅

As a developer,
I want a standalone library crate with Cargo feature flags,
So that consumers can opt-in to only the visualization features they need.

**Acceptance Criteria:**

**Given** the dashboard workspace
**When** I create `workflow-viz/Cargo.toml` with features:
- `charts` — enables egui_plot-based chart widgets
- `node-editor` — enables egui-snarl-based node graph editor
- `workflow-integration` — enables conversion between workflow-engine types and visual nodes
- `app` — enables eframe for standalone demo application
- `serde` — enables serde derives on public types
- `full` — enables all features
- `default` — enables `charts` + `node-editor`

**Then** `cargo check --features full` succeeds with zero warnings
**And** each individual feature compiles independently
**And** `--no-default-features` compiles (empty lib)

**Status:** Complete

**Complexity:** Small

---

### Story 7.2: Implement Charts Module (Line, Bar, Scatter) ✅

As a developer,
I want reusable chart widgets for line, bar, and scatter plots,
So that data can be visualized in egui applications.

**Acceptance Criteria:**

**Given** `workflow-viz` with `charts` feature enabled
**When** I use `LineChart`, `BarChart`, or `ScatterPlot` widgets:
- Each accepts a `ChartConfig` and one or more `Series`
- Each renders correctly within an egui `Ui`
- `Series` holds `Vec<DataPoint>` where `DataPoint` has `x: f64, y: f64, label: Option<String>`

**Then** charts render with proper axes, legends, and labels
**And** `ChartConfig` controls title, axis labels, dimensions, and legend visibility

**Status:** Complete

**Complexity:** Medium

---

### Story 7.3: Implement Node-Based Workflow Editor ✅

As a developer,
I want an interactive drag-and-drop node graph editor,
So that workflows can be visually designed and modified.

**Acceptance Criteria:**

**Given** `workflow-viz` with `node-editor` feature enabled
**When** I use `WorkflowEditor`:
- Nodes can be added, removed, and connected
- Right-click context menu allows adding Step, Input, Output, Condition nodes
- Connections validate port type compatibility (Trigger↔Trigger, JSON↔JSON, etc.)
- Each node has configurable inputs/outputs with typed ports

**Then** the editor renders an interactive node graph via egui-snarl
**And** `WorkflowNode` has `kind` (Step/Input/Output/Condition), `label`, `inputs`, `outputs`, `properties`
**And** node header colors differentiate by kind (blue=Step, green=Input, orange=Output, purple=Condition)

**Status:** Complete

**Complexity:** Large

---

### Story 7.4: Implement Workflow-Engine Integration ✅

As a developer,
I want to convert between `workflow-engine::WorkflowDef` and visual node graphs,
So that existing workflow definitions can be loaded into the visual editor.

**Acceptance Criteria:**

**Given** `workflow-viz` with `workflow-integration` feature enabled
**When** I call `workflow_to_nodes(&WorkflowDef)`:
- Each step becomes a Step node with proper inputs/outputs
- Workflow inputs become an Input node
- Workflow outputs become an Output node
- Conditional steps include `when` property
- Nodes are positioned with auto-layout (vertical spacing)

**And** `nodes_to_step_ids(&[(Pos2, WorkflowNode)])` extracts step action IDs

**Then** round-trip conversion preserves step identity
**And** the integration compiles only when `workflow-engine` path dependency is available

**Status:** Complete

**Complexity:** Medium

---

## Future Enhancements (Post-MVP)

**Deferred to Version 2.0:**

1. **Notification History Persistence**
   - Store encrypted notifications in `notifications` table
   - Pagination for large history
   - Search and filtering

2. **Multi-Device Sync**
   - Sync subscriptions across browsers
   - Shared key management

3. **Priority Levels**
   - High/medium/low urgency
   - Filtering and sorting

4. **Custom Notification Actions**
   - Approve/reject buttons
   - Deep links to specific app sections

5. **Mobile Native Apps**
   - iOS and Android native implementations
   - Shared backend with dashboard

6. **Multi-User Support**
   - Team/organization mode
   - Access control and permissions

**Architecture Decisions for Future Compatibility:**
- Database schema allows future `notifications` table (already defined, just not used)
- Category and source enums are extensible
- API versioning ready (all endpoints under `/api/`)

---

## Appendix: Story Reference Templates

### Story Template (for future additions)

```markdown
### Story X.Y: [Clear, Action-Oriented Title]

As a [user type],
I want [capability],
So that [value/benefit].

**Acceptance Criteria:**

**Given** [precondition]
**When** [action or trigger]
**Then** [expected outcome]

**And** [additional criterion 1]
**And** [additional criterion 2]

**Complexity:** [Small | Medium | Large]

**Dependencies:** [List of prerequisite stories]

**Technical Notes:**
- [Specific implementation detail]
- [Architecture reference]
- [Integration point]

**Testing:**
- [Unit test requirements]
- [Integration test scenario]
- [Edge cases to cover]
```

---

## Document Revision History

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2026-02-23 | 1.0 | Jack + PM Agent | Initial epic and story creation from PRD + Architecture |
| 2026-02-23 | 1.1 | Jack | Added Epic 7: Workflow Visualization Library (workflow-viz crate) |

---

**Next Steps:**
1. Review and approve epic structure and stories
2. Prioritize stories within each epic (if needed)
3. Begin implementation with Epic 1 Story 1.1
4. Track progress in sprint planning tool or issue tracker

---

*This document was generated using the BMAD Method "Create Epics and Stories" workflow. All stories are implementation-ready with complete acceptance criteria derived from PRD (prd.md) and Architecture (architecture.md) documents.*
