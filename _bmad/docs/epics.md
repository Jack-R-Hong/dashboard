---
project_name: "ZeroClaw WebPush Dashboard"
user_name: "Jack"
date: "2026-02-23"
status: "in_progress"
stepsCompleted: [1, 2]
lastStep: 2
inputDocuments:
  - "_bmad/docs/prd.md"
  - "_bmad/docs/architecture.md"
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
