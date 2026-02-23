---
project_name: "ZeroClaw WebPush Dashboard"
user_name: "Jack"
date: "2026-02-23"
status: "draft"
version: "1.0"
stepsCompleted: [1, 2, 3, 4, 5, 6, 7]
lastStep: 7
inputDocuments:
  - "_bmad/docs/architecture.md"
---

# Product Requirements Document: ZeroClaw WebPush Dashboard

> A security-first, self-hosted web dashboard for receiving and viewing end-to-end encrypted push notifications from ZeroClaw AI agents, scheduled tasks, and manual triggers — without any third-party notification services.

## Document Information

| Attribute | Value |
|-----------|-------|
| Product Name | ZeroClaw WebPush Dashboard |
| Version | 1.0 (MVP) |
| Date | 2026-02-23 |
| Author | Jack |
| Status | Draft |
| Related Documents | [Architecture Document](_bmad/docs/architecture.md) |

## 1. Executive Summary

### 1.1 Product Vision

ZeroClaw WebPush Dashboard is a full-Rust, privacy-preserving notification dashboard that enables secure delivery and viewing of highly sensitive data (financial information, credentials, AI responses, personal data) through browser push notifications, without relying on third-party notification services like Firebase or OneSignal.

The product integrates with the ZeroClaw AI agent framework, extending its Channel system with a WebPush implementation that leverages W3C Web Push Protocol (RFC 8030) while adding an additional layer of end-to-end encryption beyond the standard WebPush encryption.

### 1.2 Problem Statement

**Core Problem:**

Users running ZeroClaw AI agents or automated tasks need to receive sensitive notifications (credentials, financial data, AI responses) on their devices, but:

- Existing push notification services (Firebase, OneSignal) cannot be trusted with unencrypted sensitive content
- Browser push services (FCM, Mozilla Push) act as intermediaries and could theoretically access notification content
- WebPush's RFC 8291 encryption alone is insufficient for very high sensitivity data
- No existing solution provides both browser push capabilities AND zero-trust end-to-end encryption

**User Pain Points:**

1. **Security Gap**: Cannot safely send credentials or financial data through standard push notifications
2. **Privacy Concerns**: Third-party services see notification metadata and potentially content
3. **Integration Complexity**: Existing solutions require complex SDK integration and cloud dependencies
4. **Self-Hosting Requirement**: Personal/sensitive use cases demand full control over the notification infrastructure

### 1.3 Target Users

**Primary User Persona:**

| Attribute | Value |
|-----------|-------|
| Name | Jack (Self-use) |
| Profile | Technical user running ZeroClaw AI agents for personal automation |
| Technical Level | Expert (Rust developer, comfortable with self-hosting) |
| Use Case | Receive notifications from AI agents, cron jobs, and manual triggers |
| Data Sensitivity | Very High (financial, credentials, AI responses, personal data) |
| Scale | Single user, personal use (not multi-tenant SaaS) |

**User Environment:**
- Self-hosted infrastructure (Linux/macOS machine)
- Modern browser (Chrome, Firefox, Edge, Safari with Web Push support)
- Localhost-first setup with optional remote access via secure tunnel
- Already using ZeroClaw framework for AI agent orchestration

### 1.4 Success Metrics

| Metric | Target (MVP) | Measurement Method |
|--------|--------------|-------------------|
| **Security** | Zero plaintext leaks | Security audit: No sensitive data in logs, push service, or Service Worker |
| **Reliability** | 99% push delivery success | Backend audit log: successful deliveries / total attempts |
| **Latency** | < 5 seconds end-to-end | Time from `send()` call to decrypted display in browser |
| **Pairing Success** | 100% first-try pairing | Manual testing: OTP pairing flow completion rate |
| **User Confidence** | Subjective validation | User feels confident sending credentials via push |

### 1.5 Scope: MVP vs Future

**MVP (Version 1.0) - In Scope:**

✅ One-time OTP pairing between browser and ZeroClaw gateway  
✅ Browser push subscription registration  
✅ Receive push notifications from all three trigger types (AI events, scheduled tasks, manual)  
✅ Dual-layer encryption (WebPush RFC 8291 + XChaCha20-Poly1305 E2E)  
✅ In-memory notification display (current session only)  
✅ Category-differentiated UI (financial, credential, ai_response, personal)  
✅ E2E key rotation (manual trigger via UI)  
✅ Simple test notification (verification only)  
✅ Specific error messages with actionable fix suggestions  

**MVP - Out of Scope (Future Versions):**

❌ Notification history persistence (database storage)  
❌ Multi-device subscription sync  
❌ Notification search or filtering  
❌ Priority levels or batching optimization  
❌ Custom notification actions beyond "open dashboard"  
❌ Multi-user support or access control  
❌ Mobile native apps (web-only for MVP)  

## 2. User Stories & Use Cases

### 2.1 Primary User Journeys

#### Journey 1: Initial Setup & Pairing

**Actors:** Jack (User), ZeroClaw Gateway (System)

**Preconditions:**
- ZeroClaw daemon is running
- Dashboard application is built and running (`dx serve`)
- User has a modern browser with Web Push support

**Flow:**

1. User runs: `zeroclaw channel bind-webpush` in terminal
2. System generates 6-digit OTP and displays it in terminal
3. User opens Dashboard in browser: `https://localhost:8443`
4. Dashboard shows pairing form prompting for OTP
5. User enters the 6-digit OTP
6. System validates OTP
7. System exchanges E2E X25519 public keys between browser and gateway
8. System generates JWT signing secret and stores pairing in SQLCipher DB
9. Dashboard stores JWT in memory and displays "Pairing successful"
10. Dashboard automatically requests push subscription permission from browser
11. User clicks "Allow" on browser permission prompt
12. Dashboard registers push subscription with gateway
13. Dashboard shows "Ready to receive notifications" status

**Success Criteria:**
- OTP validation succeeds on first try
- Push subscription registered successfully
- JWT stored securely (memory-only, not localStorage)
- E2E keys exchanged and stored in encrypted database

**Error Scenarios:**
- **Invalid OTP**: Display "Invalid OTP. Please check the code in your terminal."
- **OTP Expired**: Display "OTP expired. Please run 'zeroclaw channel bind-webpush' again."
- **Push Permission Denied**: Display "Push permission denied. Please allow notifications in browser settings and refresh."

---

#### Journey 2: Receiving AI Agent Notification

**Actors:** ZeroClaw Agent (Trigger), WebPushChannel (System), Browser (Client)

**Preconditions:**
- Dashboard is paired and push subscription active
- AI agent has completed a task with sensitive result

**Flow:**

1. ZeroClaw agent calls: `channel.send(SendMessage { content: "Your BTC balance: $42,069", category: "financial", ... })`
2. WebPushChannel encrypts content with XChaCha20-Poly1305 (Layer 2 E2E)
3. WebPushChannel builds web-push SendRequest with E2E ciphertext as payload
4. web-push-core applies RFC 8291 encryption (Layer 1 transport) and VAPID signing
5. web-push-core sends HTTP POST to browser push service (FCM/Mozilla Push)
6. Push service delivers to browser (sees only Layer 1 ciphertext)
7. Browser decrypts Layer 1 (RFC 8291) and forwards Layer 2 ciphertext to Service Worker
8. Service Worker shows generic notification: "🔒 New encrypted message"
9. Service Worker forwards E2E ciphertext to Dioxus WASM app via postMessage
10. WASM app decrypts Layer 2 with X25519 shared secret
11. Dashboard displays decrypted content with financial category styling (e.g., ₿ icon, yellow badge)
12. User clicks notification or focuses dashboard window
13. Notification content is visible in dashboard UI
14. When user navigates away or closes window, plaintext is zeroized from memory

**Success Criteria:**
- Content displayed within 5 seconds of send() call
- No plaintext visible in Service Worker, push service, or network logs
- Category badge correctly identifies content type (financial)
- Plaintext is zeroized when no longer displayed

**Error Scenarios:**
- **Decryption Failure**: Display "Unable to decrypt message. E2E key may have rotated. Please re-pair or refresh."
- **Subscription Expired (410)**: Display "Subscription expired. Please re-pair the dashboard."
- **Network Error**: Display "Failed to receive notification. Check network connection."

---

#### Journey 3: Manual Key Rotation

**Actors:** Jack (User), Dashboard (Client), Gateway (System)

**Preconditions:**
- Dashboard is paired and active
- User suspects key compromise or wants to rotate keys periodically

**Flow:**

1. User navigates to Settings → Security Panel
2. User clicks "Rotate E2E Encryption Keys"
3. Dashboard shows confirmation dialog: "This will generate new encryption keys. Old notifications will not be decryptable. Continue?"
4. User clicks "Confirm"
5. Dashboard sends POST to `/api/webpush/keys/rotate` with JWT
6. Gateway generates new X25519 key pair
7. Gateway sends new public key to dashboard
8. Dashboard generates new X25519 key pair
9. Dashboard sends new public key to gateway
10. Both sides store new keys, mark old keys as inactive
11. Dashboard shows "Key rotation successful. New notifications will use new keys."
12. User can optionally trigger test notification to verify

**Success Criteria:**
- New keys generated and exchanged successfully
- Old keys marked inactive (not deleted, for audit)
- Subsequent notifications use new keys
- UI provides clear confirmation of success

**Error Scenarios:**
- **Key Generation Failure**: Display "Failed to generate new keys. Please try again or contact support."
- **Network Error During Exchange**: Display "Key exchange failed. Please retry. Your old keys are still active."

---

### 2.2 Secondary User Journeys

#### Journey 4: Testing Push Subscription

**Flow:**

1. User navigates to Settings → Push Status
2. User clicks "Send Test Notification"
3. Dashboard sends POST to `/api/webpush/test` with JWT
4. Gateway sends simple test notification: `{ title: "Test", body: "Push subscription is working ✓", category: "personal" }`
5. Notification arrives and decrypts successfully
6. Dashboard shows success message: "Test notification delivered successfully"

**Success Criteria:**
- Test notification arrives within 5 seconds
- Decryption succeeds
- UI confirms delivery

---

#### Journey 5: Error Recovery - Expired Subscription

**Flow:**

1. User's browser subscription expires (e.g., after browser reinstall or cache clear)
2. Gateway attempts to send notification
3. Push service returns 410 Gone
4. Gateway logs audit entry: subscription expired
5. Next time user opens dashboard, JWT is still valid but subscription is missing
6. Dashboard detects missing subscription and shows: "Subscription expired. Click to re-subscribe."
7. User clicks "Re-subscribe"
8. Dashboard requests new push subscription from browser
9. Dashboard registers new subscription with gateway
10. Dashboard shows "Re-subscribed successfully"

---

## 3. Functional Requirements

### 3.1 Authentication & Pairing

| ID | Requirement | Priority | Acceptance Criteria |
|----|-------------|----------|---------------------|
| AUTH-001 | System MUST support one-time OTP pairing flow | P0 | User can pair dashboard with gateway using 6-digit OTP |
| AUTH-002 | OTP MUST be 6 digits, numeric only | P0 | OTP format validated before submission |
| AUTH-003 | OTP MUST expire after 5 minutes | P0 | Expired OTPs rejected with clear error message |
| AUTH-004 | OTP MUST use constant-time comparison to prevent timing attacks | P0 | Security audit confirms constant-time validation |
| AUTH-005 | System MUST generate short-lived JWT (1 hour expiry) after successful pairing | P0 | JWT contains user ID, device ID, expiry timestamp |
| AUTH-006 | System MUST support refresh tokens (7 day expiry, single-use rotation) | P0 | Expired access token can be refreshed with valid refresh token |
| AUTH-007 | JWT and refresh tokens MUST be stored in memory only (not localStorage) | P0 | Security audit confirms no token persistence in browser storage |
| AUTH-008 | System MUST provide `/api/auth/refresh` endpoint | P0 | Refresh endpoint validates refresh token and returns new access + refresh tokens |
| AUTH-009 | User MUST be able to unpair device from ZeroClaw CLI: `zeroclaw channel unbind-webpush <device>` | P1 | CLI command revokes pairing and invalidates all tokens |

### 3.2 Push Subscription Management

| ID | Requirement | Priority | Acceptance Criteria |
|----|-------------|----------|---------------------|
| SUB-001 | Dashboard MUST request push notification permission from browser during pairing | P0 | Browser permission prompt appears automatically after OTP validation |
| SUB-002 | Dashboard MUST register push subscription with gateway after permission granted | P0 | POST to `/api/webpush/subscribe` with subscription JSON (endpoint, p256dh, auth) |
| SUB-003 | System MUST validate push subscription endpoints are HTTPS and from known push services | P0 | Only allow endpoints from FCM, Mozilla Push, Windows Push, Apple Push |
| SUB-004 | System MUST store subscriptions in SQLCipher DB (`subscriptions` table) | P0 | Subscription stored with id, endpoint, p256dh, auth, created_at, active flag |
| SUB-005 | Dashboard MUST detect expired subscriptions and prompt re-subscription | P1 | 410 Gone response from push service triggers re-subscription flow |
| SUB-006 | System MUST provide `/api/webpush/subscribe` (POST) and `/api/webpush/unsubscribe` (POST) endpoints | P0 | Endpoints authenticated with JWT |
| SUB-007 | Unsubscribe MUST soft-delete subscription (set active=0) rather than hard delete | P1 | Audit trail maintained for historical subscriptions |

### 3.3 Notification Delivery (Server-Side)

| ID | Requirement | Priority | Acceptance Criteria |
|----|-------------|----------|---------------------|
| SEND-001 | WebPushChannel MUST implement ZeroClaw Channel trait | P0 | `impl Channel for WebPushChannel` compiles and passes ZeroClaw integration tests |
| SEND-002 | System MUST encrypt notification content with XChaCha20-Poly1305 before sending (Layer 2 E2E) | P0 | Payload encrypted with 24-byte random nonce + shared X25519 secret |
| SEND-003 | System MUST generate random 24-byte nonce for each notification | P0 | Nonce uniqueness validated in crypto unit tests |
| SEND-004 | System MUST send E2E ciphertext via web-push-core PushService (applies Layer 1 RFC 8291) | P0 | web-push-core::PushService::send() called with E2E ciphertext as payload |
| SEND-005 | System MUST use VAPID authentication (RFC 8292) for all push requests | P0 | VAPID signature included in web-push HTTP request |
| SEND-006 | System MUST support TTL (time-to-live) for notifications, default 24 hours | P1 | SendRequest includes ttl parameter |
| SEND-007 | System MUST handle push service responses: 201 (success), 404 (not found), 410 (gone), 429 (rate limit) | P0 | Each response code handled with appropriate action (log success, remove expired subscription, retry on rate limit) |
| SEND-008 | System MUST log all send attempts to audit log (via web-push-core Database) | P1 | Audit log includes timestamp, endpoint, status code, category |
| SEND-009 | System MUST support all three trigger types: AI events, scheduled tasks, manual | P0 | Each trigger type can successfully send notifications |
| SEND-010 | System MUST support four data categories: financial, credential, ai_response, personal | P0 | Category field validated and included in metadata |

### 3.4 Notification Reception (Client-Side)

| ID | Requirement | Priority | Acceptance Criteria |
|----|-------------|----------|---------------------|
| RECV-001 | Service Worker MUST show generic notification "🔒 New encrypted message" (never plaintext) | P0 | Security audit confirms no plaintext in Service Worker or notification display |
| RECV-002 | Service Worker MUST forward E2E ciphertext to Dioxus WASM app via postMessage | P0 | postMessage event includes `type: "PUSH_RECEIVED"` and `e2eCiphertext` |
| RECV-003 | WASM app MUST listen for Service Worker postMessage events | P0 | use_push_listener hook registers message event handler |
| RECV-004 | WASM app MUST decrypt E2E ciphertext with XChaCha20-Poly1305 | P0 | Decryption succeeds and recovers original plaintext |
| RECV-005 | WASM app MUST derive shared secret using X25519 DH (browser private key + gateway public key) | P0 | Shared secret matches gateway's derived secret |
| RECV-006 | WASM app MUST zeroize decrypted plaintext after rendering to UI | P0 | Zeroize called when component unmounts or user navigates away |
| RECV-007 | Dashboard MUST display notifications in current session only (in-memory, no persistence) | P0 | Notifications lost on page refresh (MVP scope) |
| RECV-008 | Dashboard MUST display category badge for each notification | P0 | Visual indicator: financial (₿ yellow), credential (🔑 red), ai_response (🤖 blue), personal (👤 gray) |
| RECV-009 | Credential category MUST auto-hide content until user clicks "Reveal" | P0 | Content obscured by default, clickable to reveal, auto-hide after 10 seconds |
| RECV-010 | Notification click MUST focus dashboard window if open, or open new window if closed | P1 | Service Worker notificationclick event handled |

### 3.5 Key Management

| ID | Requirement | Priority | Acceptance Criteria |
|----|-------------|----------|---------------------|
| KEY-001 | System MUST generate X25519 key pairs during pairing (both gateway and dashboard) | P0 | Key pairs generated using x25519-dalek |
| KEY-002 | Public keys MUST be exchanged during pairing flow | P0 | Both sides store each other's public key |
| KEY-003 | Private keys MUST be stored in SQLCipher DB (gateway) or WASM memory (dashboard) | P0 | No private key in localStorage or unencrypted storage |
| KEY-004 | System MUST derive shared secret using X25519 DH for encryption/decryption | P0 | encrypt(plaintext, shared_secret) ↔ decrypt(ciphertext, shared_secret) roundtrip succeeds |
| KEY-005 | System MUST support manual E2E key rotation via `/api/webpush/keys/rotate` | P0 | POST endpoint generates new key pairs and exchanges public keys |
| KEY-006 | Key rotation MUST mark old keys inactive (not delete) | P1 | keys table has active flag, old keys set to active=0 |
| KEY-007 | System MUST provide `/api/webpush/keys` GET endpoint to fetch current server public key | P0 | Dashboard can retrieve server public key for verification |
| KEY-008 | All sensitive key material MUST implement Zeroize + ZeroizeOnDrop | P0 | Security audit confirms all key types implement zeroize traits |

### 3.6 User Interface

| ID | Requirement | Priority | Acceptance Criteria |
|----|-------------|----------|---------------------|
| UI-001 | Dashboard MUST show pairing form on first visit (unauthenticated state) | P0 | OTP input field, submit button, instructions |
| UI-002 | Dashboard MUST show main dashboard view after successful pairing | P0 | Notification list, status indicator, settings link |
| UI-003 | Dashboard MUST show notification list with category-differentiated styling | P0 | Each notification shows: title, body (or "Reveal" for credentials), category badge, timestamp |
| UI-004 | Dashboard MUST show push subscription status indicator | P0 | Visual indicator: ✅ Active, ⚠️ Expired, ❌ Not subscribed |
| UI-005 | Dashboard MUST provide Settings page with: Subscription Manager, Key Rotation, Test Notification | P0 | Settings accessible from main dashboard, all controls functional |
| UI-006 | Security Panel MUST show current key info (key ID, created date) and rotation button | P0 | Key info displayed, rotation button triggers confirmation dialog |
| UI-007 | Test notification button MUST send simple test and show result | P0 | Button sends test, UI shows success or error message |
| UI-008 | Error messages MUST be specific and actionable | P0 | Each error scenario (expired subscription, decryption failure, network error) shows unique message with fix suggestion |
| UI-009 | Dashboard MUST use TailwindCSS utility classes (no custom CSS) | P1 | All styling via Tailwind, consistent design system |
| UI-010 | Dashboard MUST be responsive (desktop + tablet, mobile optional for MVP) | P1 | Layout adapts to screen width ≥ 768px |

### 3.7 API Endpoints

| ID | Endpoint | Method | Auth | Description | Priority |
|----|----------|--------|------|-------------|----------|
| API-001 | `/api/webpush/pair` | POST | OTP | Initial pairing, exchange E2E public keys, return JWT | P0 |
| API-002 | `/api/webpush/subscribe` | POST | JWT | Register push subscription | P0 |
| API-003 | `/api/webpush/unsubscribe` | POST | JWT | Remove push subscription | P0 |
| API-004 | `/api/webpush/keys` | GET | JWT | Fetch server E2E public key | P0 |
| API-005 | `/api/webpush/keys/rotate` | POST | JWT | Trigger E2E key rotation | P0 |
| API-006 | `/api/webpush/test` | POST | JWT | Send test notification | P0 |
| API-007 | `/api/auth/refresh` | POST | Refresh Token | Refresh JWT | P0 |
| API-008 | `/api/health` | GET | None | Health check | P1 |

**API Error Response Standard:**

```json
{
  "code": "SUBSCRIPTION_EXPIRED",
  "message": "Subscription expired. Please re-pair the dashboard.",
  "retry_after": null
}
```

Error codes MUST be machine-readable and MUST NOT leak sensitive information.

### 3.8 Security Requirements

| ID | Requirement | Priority | Acceptance Criteria |
|----|-------------|----------|---------------------|
| SEC-001 | System MUST use dual-layer encryption: RFC 8291 (transport) + XChaCha20-Poly1305 (E2E) | P0 | Security audit confirms both layers applied |
| SEC-002 | No plaintext MUST be visible in: logs, push service, Service Worker, browser DevTools Network tab | P0 | Manual inspection of all layers confirms ciphertext only |
| SEC-003 | All secrets MUST be zeroized from memory after use | P0 | Zeroize trait implementation audit |
| SEC-004 | Database MUST use SQLCipher with Argon2id-derived key | P0 | Database file encrypted, master password required |
| SEC-005 | All API endpoints (except /health) MUST require JWT authentication | P0 | Unauthenticated requests return 401 |
| SEC-006 | JWT MUST be validated for signature, expiry, and revocation | P0 | Invalid/expired JWTs rejected |
| SEC-007 | System MUST use HTTPS for all API communication (localhost with self-signed cert for dev) | P0 | No HTTP traffic allowed |
| SEC-008 | Service Worker MUST NOT decrypt E2E content | P0 | Code review confirms no crypto library in sw.js |
| SEC-009 | Constant-time comparison MUST be used for OTP and token validation | P0 | ring::constant_time used for all secret comparisons |
| SEC-010 | System MUST validate all user inputs (OTP format, subscription endpoint format) | P0 | Input validation tests pass |

## 4. Non-Functional Requirements

### 4.1 Performance

| ID | Requirement | Target | Priority |
|----|-------------|--------|----------|
| PERF-001 | End-to-end notification latency (send to decrypt) | < 5 seconds | P0 |
| PERF-002 | Dashboard initial load time | < 2 seconds | P1 |
| PERF-003 | Decryption latency (WASM) | < 100ms | P1 |
| PERF-004 | Database query latency (subscription lookup) | < 50ms | P1 |
| PERF-005 | Support at least 10 notifications per minute without degradation | 10/min | P1 |

### 4.2 Reliability

| ID | Requirement | Target | Priority |
|----|-------------|--------|----------|
| REL-001 | Push delivery success rate (when subscription valid) | ≥ 99% | P0 |
| REL-002 | System uptime (self-hosted) | ≥ 99% (user responsibility) | P1 |
| REL-003 | Database corruption protection | SQLite WAL mode + SQLCipher integrity checks | P0 |
| REL-004 | Graceful degradation when push service unavailable | Log error, retry with exponential backoff | P1 |

### 4.3 Scalability

| ID | Requirement | Target | Priority |
|----|-------------|--------|----------|
| SCALE-001 | Support single user only (MVP scope) | 1 user | P0 |
| SCALE-002 | Support up to 5 concurrent browser sessions (tabs/devices) per user | 5 sessions | P1 |
| SCALE-003 | Database size growth | Minimal (no history persistence in MVP) | P1 |

### 4.4 Usability

| ID | Requirement | Target | Priority |
|----|-------------|--------|----------|
| USE-001 | Pairing flow MUST complete in < 1 minute | < 60s | P0 |
| USE-002 | Error messages MUST provide actionable fix suggestions | 100% of errors | P0 |
| USE-003 | Credential category auto-hide MUST protect against shoulder surfing | Content obscured by default | P0 |
| USE-004 | UI MUST follow consistent design language (TailwindCSS) | Visual consistency audit | P1 |

### 4.5 Maintainability

| ID | Requirement | Target | Priority |
|----|-------------|--------|----------|
| MAINT-001 | Code MUST follow Rust naming conventions (snake_case, PascalCase) | 100% compliance | P1 |
| MAINT-002 | All public APIs MUST have rustdoc comments | 100% coverage | P1 |
| MAINT-003 | Critical crypto functions MUST have unit tests | 100% coverage | P0 |
| MAINT-004 | Error types MUST use thiserror | All custom errors | P1 |

### 4.6 Portability

| ID | Requirement | Target | Priority |
|----|-------------|--------|----------|
| PORT-001 | Dashboard MUST run on Linux and macOS | Both platforms | P0 |
| PORT-002 | Dashboard MUST support Chrome, Firefox, Edge, Safari | All major browsers | P0 |
| PORT-003 | Single binary deployment (no external dependencies) | Single executable | P1 |

## 5. Technical Constraints & Dependencies

### 5.1 Technology Stack (Dictated by Architecture)

| Layer | Technology | Version | Rationale |
|-------|------------|---------|-----------|
| Frontend | Dioxus (WASM) | 0.7.3 | Full Rust stack, type-safe reactivity |
| Backend | Axum (embedded in Dioxus fullstack) | Latest | Lightweight, Rust-native HTTP server |
| Database | SQLite + SQLCipher | rusqlite + bundled-sqlcipher | Full-DB encryption, single-file |
| WebPush (Transport) | web-push-core (local `../web-push/crates/core`) | 0.1.0 | RFC 8291 + VAPID, our own library |
| E2E Encryption | XChaCha20-Poly1305 | chacha20poly1305 | 24-byte nonce safety, WASM-friendly |
| Key Exchange | X25519 | x25519-dalek | Modern ECDH, fast |
| Key Derivation | Argon2id | argon2 | Memory-hard, side-channel resistant |
| Secret Zeroization | Zeroize | zeroize | Memory-safe secret lifecycle |
| Auth | JWT | jsonwebtoken | Standard token format |
| Styling | TailwindCSS | Latest | Utility-first CSS |
| Build Tool | dioxus-cli (dx) | 0.7.3 | WASM bundling, hot-reload |

### 5.2 External Dependencies

| Dependency | Type | Location | Constraint |
|------------|------|----------|------------|
| web-push workspace | Local Rust workspace | `../web-push/` | MUST be available at build time |
| ZeroClaw framework | Integration target | System-installed | Channel trait compatibility |
| Browser Push Service | Infrastructure | FCM / Mozilla Push / WNS / APNS | HTTPS endpoints only |

### 5.3 Browser Requirements

| Requirement | Rationale |
|-------------|-----------|
| Web Push API support | Core functionality |
| Service Worker support | Push event handling |
| WebAssembly support | Dioxus WASM runtime |
| Web Crypto API support | VAPID key conversion (optional) |
| postMessage API | Service Worker ↔ WASM communication |

### 5.4 Infrastructure Constraints

| Constraint | Impact |
|------------|--------|
| HTTPS required for Web Push | Development needs self-signed cert or localhost exception |
| Service Worker requires standalone JS file | Cannot use WASM directly as Service Worker |
| Push service is mandatory intermediary | Design assumes push service as blind relay |
| Single-user, self-hosted only | No multi-tenancy, no cloud infrastructure |

## 6. Data Model

### 6.1 Database Schema (SQLCipher)

**Database File:** `~/.zeroclaw/dashboard.db` (encrypted with Argon2id-derived key)

#### Table: `subscriptions`

```sql
CREATE TABLE subscriptions (
    id          TEXT PRIMARY KEY,        -- UUID
    endpoint    TEXT NOT NULL,           -- Browser push service URL (HTTPS)
    p256dh      BLOB NOT NULL,          -- Client public key (RFC 8291, base64-decoded)
    auth        BLOB NOT NULL,          -- Client auth secret (RFC 8291, base64-decoded)
    created_at  INTEGER NOT NULL,       -- Unix timestamp
    last_used   INTEGER,                -- Last successful push timestamp
    user_agent  TEXT,                   -- Browser identifier
    active      INTEGER DEFAULT 1       -- Soft delete flag (0 = inactive)
);
```

#### Table: `keys`

```sql
CREATE TABLE keys (
    key_id      TEXT PRIMARY KEY,       -- UUID
    key_type    TEXT NOT NULL,           -- 'e2e_private' | 'e2e_public'
    key_data    BLOB NOT NULL,          -- X25519 key material (32 bytes)
    created_at  INTEGER NOT NULL,       -- Unix timestamp
    expires_at  INTEGER,                -- Optional expiry (NULL = no expiry)
    active      INTEGER DEFAULT 1       -- 1 = active, 0 = rotated/inactive
);
```

#### Table: `pairing`

```sql
CREATE TABLE pairing (
    id          TEXT PRIMARY KEY,       -- UUID
    device_name TEXT NOT NULL,          -- User-agent or device identifier
    jwt_secret  BLOB NOT NULL,          -- JWT signing secret (32 bytes)
    e2e_pubkey  BLOB NOT NULL,          -- Browser's E2E public key (32 bytes)
    paired_at   INTEGER NOT NULL,       -- Unix timestamp
    last_seen   INTEGER                 -- Last JWT validation timestamp
);
```

**Note:** `notifications` table is NOT implemented in MVP (no persistence).

### 6.2 In-Memory Data Structures (WASM)

| Structure | Type | Lifetime | Purpose |
|-----------|------|----------|---------|
| Notification List | `Signal<Vec<DecryptedNotification>>` | Current session | Display notifications in UI |
| E2E Private Key | `Signal<E2ePrivateKey>` (ZeroizeOnDrop) | Current session | Decrypt incoming notifications |
| JWT Token | `Signal<Option<String>>` | Current session | API authentication |
| Refresh Token | `Signal<Option<String>>` | Current session | JWT refresh |

### 6.3 Data Categories

| Category | Display | Auto-Hide | Icon | Color |
|----------|---------|-----------|------|-------|
| `financial` | Visible | No | ₿ | Yellow (#FCD34D) |
| `credential` | Hidden by default | Yes (reveal on click, auto-hide after 10s) | 🔑 | Red (#F87171) |
| `ai_response` | Visible | No | 🤖 | Blue (#60A5FA) |
| `personal` | Visible | No | 👤 | Gray (#9CA3AF) |

## 7. User Interface Specification

### 7.1 Component Hierarchy

```
App
├── AuthGate (routes based on auth status)
│   ├── PairingForm (OTP input)
│   └── SessionManager (JWT lifecycle, auto-refresh)
├── Dashboard (main view, authenticated)
│   ├── NotificationList (in-memory feed)
│   │   └── NotificationCard (category-specific rendering)
│   ├── PushStatus (subscription status indicator)
│   └── SecurityPanel (key info, rotation button)
├── Settings
│   ├── SubscriptionManager (re-subscribe, unsubscribe)
│   ├── KeyRotation (trigger rotation)
│   └── TestNotification (send test)
└── ServiceWorkerBridge (JS interop, push listener)
```

### 7.2 Screen Mockups (Functional Description)

#### Screen 1: Pairing Form (Unauthenticated)

**Layout:**
- Centered card on blank page
- Title: "Pair ZeroClaw Dashboard"
- Instructions: "Run 'zeroclaw channel bind-webpush' in terminal and enter the 6-digit code"
- OTP input field (6 digits, numeric only, auto-focus)
- "Pair" button (disabled until 6 digits entered)
- Error message area (red text, appears on invalid OTP)

**Interactions:**
- User types OTP → button enables when 6 digits entered
- Click "Pair" → validates OTP, shows loading spinner
- Success → transitions to Dashboard
- Failure → shows error message

---

#### Screen 2: Dashboard (Main View, Authenticated)

**Layout:**
- Header bar:
  - Logo/Title: "🔒 ZeroClaw Dashboard"
  - Push status indicator: ✅ "Active" | ⚠️ "Expired" | ❌ "Not subscribed"
  - Settings icon (link to Settings page)
- Main content area:
  - Notification List (scrollable, newest first)
    - Each notification card shows:
      - Category badge (icon + color)
      - Title (if any, or "Notification")
      - Body (plaintext for visible categories, "Click to reveal" for credential)
      - Timestamp (relative: "2 minutes ago")
  - Empty state (when no notifications): "No notifications yet. Send a test from Settings."

**Interactions:**
- Click credential notification → reveals content for 10 seconds, then auto-hides
- Click notification card → focuses that notification (optional visual feedback)
- Scroll → load more (N/A for MVP, all in-memory)

---

#### Screen 3: Settings Page

**Layout:**
- Back button (return to Dashboard)
- Sections (vertical stack):

**Section 1: Subscription Manager**
- Current subscription status: "Subscribed since [date]" or "Not subscribed"
- Endpoint: `https://fcm.googleapis.com/...` (truncated)
- Buttons: "Re-subscribe" (if expired), "Unsubscribe" (if active)

**Section 2: Security Panel**
- Current E2E key info:
  - Key ID: `550e8400-e29b-41d4-a716-446655440000`
  - Created: `2026-02-23 14:32:00`
  - Status: Active
- Button: "Rotate Encryption Keys" → opens confirmation dialog

**Section 3: Test Notification**
- Description: "Send a test notification to verify push subscription."
- Button: "Send Test" → triggers test notification
- Result message: "Test sent successfully ✓" or "Test failed: [error]"

**Interactions:**
- Click "Rotate Encryption Keys" → confirmation dialog → POST to rotate endpoint → success message
- Click "Send Test" → POST to test endpoint → shows result

---

### 7.3 Category-Specific UI Rendering

| Category | Title | Body | Badge | Additional Styling |
|----------|-------|------|-------|--------------------|
| `financial` | Notification title or "Financial Alert" | Plaintext visible | ₿ Yellow badge | Yellow left border on card |
| `credential` | "Credential Notification" | "Click to reveal" (button) | 🔑 Red badge | Red left border, content hidden by default |
| `ai_response` | "AI Agent Response" | Plaintext visible | 🤖 Blue badge | Blue left border |
| `personal` | Notification title or "Personal Message" | Plaintext visible | 👤 Gray badge | Gray left border |

**Credential Reveal Interaction:**
1. Initial state: "Click to reveal" button
2. User clicks → decrypted content displayed in monospace font
3. After 10 seconds → content auto-hides, button shows "Click to reveal" again
4. User can manually re-hide by clicking "Hide" button

---

## 8. Error Handling & Edge Cases

### 8.1 Error Scenarios & Messages

| Scenario | User-Visible Error Message | System Action |
|----------|---------------------------|---------------|
| Invalid OTP | "Invalid OTP. Please check the code in your terminal." | Reject pairing, log attempt |
| Expired OTP | "OTP expired. Please run 'zeroclaw channel bind-webpush' again." | Reject pairing, clear OTP |
| Push permission denied | "Push permission denied. Please allow notifications in browser settings and refresh." | Show re-subscribe prompt |
| Subscription expired (410) | "Subscription expired. Please re-pair the dashboard." | Mark subscription inactive, prompt re-subscribe |
| Decryption failure | "Unable to decrypt message. E2E key may have rotated. Please re-pair or refresh." | Log error, skip notification display |
| Network error (send) | "Failed to send notification. Check network connection." | Retry with exponential backoff (server-side) |
| Network error (receive) | "Connection lost. Retrying..." | Auto-reconnect attempt |
| Key rotation failure | "Failed to rotate keys. Please try again or contact support." | Rollback to old keys, log error |
| JWT expired (no refresh token) | "Session expired. Please re-pair the dashboard." | Redirect to pairing form |
| JWT invalid (signature) | "Authentication failed. Please re-pair the dashboard." | Reject request, clear stored JWT |
| Database locked | "Database is busy. Please try again." | Retry with backoff |
| VAPID key missing | "Push service configuration error. Please contact administrator." | Server-side: log critical error, fail gracefully |

### 8.2 Edge Cases

| Edge Case | Handling |
|-----------|----------|
| User clears browser cache | JWT and keys lost → user must re-pair |
| User opens dashboard in multiple tabs | All tabs receive push notifications (same subscription) |
| Push notification arrives when dashboard closed | Service Worker shows generic notification, ciphertext queued for next session (dropped in MVP) |
| User rotates keys while notification in transit | Decryption fails → error message suggests key rotation |
| Browser push service temporarily unavailable | Retry with exponential backoff (up to 3 attempts), then log failure |
| User denies notification permission after pairing | Dashboard shows "Permission denied" error, prompts re-enable instructions |
| Multiple OTP pairing attempts (brute force) | Rate limit: max 5 attempts per 5 minutes, then block for 15 minutes |
| Database file corrupted | SQLCipher integrity check fails → error message suggests restore from backup |
| Service Worker not registered | Dashboard detects missing SW registration → auto-register on page load |

---

## 9. Testing Requirements

### 9.1 Unit Testing

| Module | Coverage Target | Key Test Cases |
|--------|----------------|----------------|
| Crypto (XChaCha20-Poly1305) | 100% | Encryption roundtrip, wrong key fails, nonce uniqueness |
| Key derivation (X25519) | 100% | Shared secret matches on both sides, invalid keys rejected |
| JWT validation | 100% | Valid token passes, expired token fails, invalid signature fails |
| OTP validation | 100% | Valid OTP passes, invalid fails, expired fails, constant-time comparison |
| Subscription validation | 100% | Valid HTTPS endpoint passes, HTTP fails, unknown domain fails |
| Zeroize | 100% | Memory zeroed after drop for all sensitive types |

### 9.2 Integration Testing

| Flow | Test Cases |
|------|------------|
| Pairing flow | End-to-end pairing with valid OTP → JWT issued → keys exchanged |
| Push delivery | Send notification → arrives at browser → decrypts correctly → displays in UI |
| Key rotation | Trigger rotation → new keys exchanged → subsequent notifications use new keys |
| Subscription expiry | Simulate 410 response → subscription marked inactive → UI prompts re-subscribe |
| JWT refresh | Access token expires → refresh token used → new tokens issued |

### 9.3 Security Testing

| Test | Expected Result |
|------|----------------|
| Inspect push service payload | Only ciphertext visible, no plaintext |
| Inspect Service Worker logs | No plaintext logged, only generic messages |
| Inspect browser DevTools Network tab | No plaintext in any request/response |
| Attempt decryption with wrong key | Decryption fails with error |
| Timing attack on OTP validation | Constant-time comparison prevents timing leak |
| SQL injection in API inputs | Input validation prevents injection |

### 9.4 Browser Compatibility Testing

| Browser | Version | Test Coverage |
|---------|---------|---------------|
| Chrome | Latest stable | Full manual test |
| Firefox | Latest stable | Full manual test |
| Edge | Latest stable | Smoke test |
| Safari | Latest stable (macOS) | Smoke test |

---

## 10. Deployment & Operations

### 10.1 Deployment Architecture

```
┌─────────────────────────────────────────────┐
│          Your Machine (localhost)            │
│                                             │
│  ┌──────────────┐   ┌──────────────────┐   │
│  │ ZeroClaw     │   │ Dioxus Dashboard  │   │
│  │ Daemon       │   │ (dx serve)        │   │
│  │              │   │                   │   │
│  │ WebPush      │   │ Axum Server       │   │
│  │ Channel      │───│ (fullstack)       │   │
│  │              │   │                   │   │
│  │ 127.0.0.1    │   │ 127.0.0.1:8443   │   │
│  │ :3000        │   │ (HTTPS)           │   │
│  └──────────────┘   └──────────────────┘   │
│                                             │
│  Optional: Cloudflare Tunnel / Tailscale    │
│  (for remote access)                        │
└─────────────────────────────────────────────┘
         │
         ▼ (WebPush via FCM/Mozilla Push)
┌─────────────────────────────────────────────┐
│  Browser (Chrome/Firefox/Edge/Safari)        │
│  ├── Service Worker (sw.js)                 │
│  ├── Dioxus WASM App (dashboard.wasm)       │
│  └── E2E decryption in WASM sandbox         │
└─────────────────────────────────────────────┘
```

### 10.2 Build & Run Instructions

**Prerequisites:**
- Rust stable (latest)
- dioxus-cli 0.7.3: `cargo install dioxus-cli`
- `../web-push` workspace available at build time
- Self-signed certificate for HTTPS (development) or Cloudflare Tunnel (production)

**Build:**
```bash
cd zeroclaw-dashboard
dx build --release
```

**Run (Development):**
```bash
dx serve
# Opens browser at https://localhost:8443
```

**Run (Production - systemd service):**
```bash
# Install binary
cargo build --release
sudo cp target/release/zeroclaw-dashboard /usr/local/bin/

# Create systemd service
sudo tee /etc/systemd/system/zeroclaw-dashboard.service << EOF
[Unit]
Description=ZeroClaw WebPush Dashboard
After=network.target

[Service]
Type=simple
User=jack
Environment="ZCD_MASTER_PASSWORD=<master-password>"
ExecStart=/usr/local/bin/zeroclaw-dashboard
Restart=on-failure

[Install]
WantedBy=multi-user.target
EOF

sudo systemctl enable zeroclaw-dashboard
sudo systemctl start zeroclaw-dashboard
```

### 10.3 Configuration

**Environment Variables:**

| Variable | Description | Required | Example |
|----------|-------------|----------|---------|
| `ZCD_MASTER_PASSWORD` | Master password for SQLCipher database | Yes | (secure password) |
| `ZCD_DB_PATH` | Path to SQLCipher database file | No | `~/.zeroclaw/dashboard.db` (default) |
| `ZCD_BIND_ADDR` | Server bind address | No | `127.0.0.1:8443` (default) |
| `ZCD_CERT_PATH` | HTTPS certificate path | No | (self-signed or tunnel) |
| `ZCD_KEY_PATH` | HTTPS private key path | No | (self-signed or tunnel) |

### 10.4 Backup & Recovery

**Backup:**
```bash
# Database file is encrypted at rest
cp ~/.zeroclaw/dashboard.db ~/.zeroclaw/dashboard.db.backup
```

**Recovery:**
```bash
# Restore from backup
cp ~/.zeroclaw/dashboard.db.backup ~/.zeroclaw/dashboard.db
# Restart service
sudo systemctl restart zeroclaw-dashboard
```

**Data Loss Scenarios:**
- **Database file lost:** User must re-pair dashboard (no notification history in MVP)
- **Master password forgotten:** Database unrecoverable (by design)
- **Browser cache cleared:** User must re-pair (JWT and keys lost)

---

## 11. Success Criteria & Acceptance

### 11.1 MVP Launch Criteria

| Criterion | Definition of Done |
|-----------|--------------------|
| Pairing | User can pair dashboard with gateway using OTP in < 1 minute |
| Push subscription | Browser permission granted and subscription registered successfully |
| Notification delivery | All three trigger types (AI events, scheduled, manual) can send notifications |
| Encryption | Security audit confirms dual-layer encryption, no plaintext leaks |
| Decryption | Notifications decrypt correctly and display with category-specific styling |
| Key rotation | User can manually rotate E2E keys via UI |
| Error handling | All error scenarios display specific, actionable messages |
| Browser compatibility | Functional on Chrome, Firefox, Edge, Safari (latest stable) |
| Documentation | README with setup instructions, architecture diagram, API reference |

### 11.2 Post-Launch Metrics (Week 1)

| Metric | Target |
|--------|--------|
| Pairing success rate | 100% (manual testing by user) |
| Push delivery latency | < 5 seconds (95th percentile) |
| Decryption success rate | 100% (when subscription valid) |
| Zero security incidents | No plaintext leaks in logs or network traffic |

---

## 12. Out of Scope (Future Roadmap)

### 12.1 Version 2.0 Considerations

- **Notification history persistence**: Store encrypted notifications in database, pagination, search
- **Multi-device sync**: Sync subscriptions and keys across multiple browsers
- **Priority levels**: High/medium/low priority notifications with filtering
- **Notification actions**: Custom buttons (e.g., "Approve transaction", "View details")
- **Batching**: Group multiple notifications into single push (reduce battery drain)
- **Mobile apps**: Native iOS/Android apps (instead of web-only)
- **Multi-user support**: Extend to team/organization use (with access control)

### 12.2 Explicitly Deferred Features

❌ Notification sound customization  
❌ Rich media attachments (images, videos)  
❌ Notification templates  
❌ Scheduled notification delivery  
❌ Notification analytics/statistics  
❌ Integration with other channels (email, SMS)  
❌ AI-powered notification summarization  

---

## 13. Glossary

| Term | Definition |
|------|------------|
| **WebPush** | W3C Web Push Protocol (RFC 8030) for delivering push notifications via browser push services |
| **VAPID** | Voluntary Application Server Identification (RFC 8292), authentication mechanism for WebPush |
| **RFC 8291** | Message Encryption for Web Push standard (AES-128-GCM, ECDH on P-256) |
| **E2E Encryption** | End-to-end encryption (XChaCha20-Poly1305) applied on top of WebPush encryption |
| **Push Service** | Browser vendor's server (FCM, Mozilla Push, WNS, APNS) that relays push notifications |
| **Service Worker** | Background JavaScript worker that handles push events in browser |
| **Pairing** | One-time OTP-based authentication flow to establish trust between dashboard and gateway |
| **Subscription** | Browser push subscription (endpoint + p256dh + auth keys) |
| **OTP** | One-Time Password, 6-digit numeric code for pairing |
| **JWT** | JSON Web Token, used for API authentication after pairing |
| **SQLCipher** | SQLite extension providing full-database encryption |
| **Argon2id** | Memory-hard key derivation function for deriving database encryption key |
| **X25519** | Elliptic curve Diffie-Hellman key exchange algorithm |
| **XChaCha20-Poly1305** | Authenticated encryption cipher with extended nonce (24 bytes) |
| **Zeroize** | Securely overwrite memory containing sensitive data before deallocation |
| **ZeroClaw** | AI agent orchestration framework with Channel-based messaging system |
| **Channel** | ZeroClaw abstraction for message delivery (e.g., Telegram, Email, WebPush) |

---

## 14. Appendices

### Appendix A: Related Documents

- [Architecture Document](_bmad/docs/architecture.md) - Complete technical architecture and decisions
- [ZeroClaw Documentation](https://github.com/zeroclaw/zeroclaw) - ZeroClaw framework reference
- [RFC 8030](https://datatracker.ietf.org/doc/html/rfc8030) - Generic Event Delivery Using HTTP Push
- [RFC 8291](https://datatracker.ietf.org/doc/html/rfc8291) - Message Encryption for Web Push
- [RFC 8292](https://datatracker.ietf.org/doc/html/rfc8292) - Voluntary Application Server Identification (VAPID)

### Appendix B: Assumptions

1. User has technical expertise to self-host and manage infrastructure
2. User runs ZeroClaw daemon as primary use case (not standalone dashboard)
3. Browser push services (FCM, Mozilla Push) remain available and free
4. Single-user deployment is sufficient (no multi-tenancy needed)
5. Notification volume is moderate (< 100/day)
6. User accepts loss of notifications on page refresh (no persistence in MVP)

### Appendix C: Risk Assessment

| Risk | Likelihood | Impact | Mitigation |
|------|-----------|--------|------------|
| Browser push service outage | Medium | High | Graceful degradation, retry logic, user notification |
| Database corruption | Low | High | SQLite WAL mode, integrity checks, backup documentation |
| Key compromise | Low | Critical | Key rotation feature, zeroize implementation, security audit |
| Browser compatibility issues | Medium | Medium | Multi-browser testing, progressive enhancement |
| User forgets master password | Medium | High | Clear documentation warning, no password recovery by design |
| Push subscription expiry | Medium | Medium | Automatic re-subscription flow, clear error messages |

### Appendix D: Open Questions (To Be Resolved During Implementation)

1. Should key rotation invalidate all existing subscriptions? (Current assumption: No, subscriptions remain valid)
2. Should dashboard show a warning when E2E keys are older than 90 days? (Deferred to v2)
3. Should test notification use a fixed category or allow user to select? (Current: Fixed "personal" category)
4. Should dashboard auto-refresh JWT proactively before expiry? (Current: Reactive refresh on 401)

---

**PRD Document Status:** Draft  
**Next Steps:** Review with stakeholder (Jack) → Architecture validation → Epic and story breakdown → Implementation

**Approval:**

| Role | Name | Date | Signature |
|------|------|------|-----------|
| Product Manager | Jack | 2026-02-23 | _Pending_ |
| Architect | (Reference: architecture.md) | 2026-02-23 | _Complete_ |
| Technical Lead | Jack | 2026-02-23 | _Pending_ |

---

*PRD created using BMAD Method PRD Create Workflow v1.0*
