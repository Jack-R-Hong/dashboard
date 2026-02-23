---
project_name: "ZeroClaw WebPush Dashboard"
user_name: "Jack"
date: "2026-02-23"
status: "complete"
stepsCompleted: [1, 2, 3, 4, 5, 6, 7]
lastStep: 7
inputDocuments: []
---

# Architecture: ZeroClaw WebPush Dashboard

> A full-Rust, security-first dashboard application using Dioxus for the frontend and ZeroClaw as the WebPush notification infrastructure. Delivers encrypted push notifications for sensitive private data without third-party notification services.

## Project Context Analysis

### Requirements Overview

**Functional Requirements:**

This project delivers two complementary artifacts:

| Deliverable | Description |
|-------------|-------------|
| **ZeroClaw WebPush Channel** | Rust trait implementation integrating into ZeroClaw's Channel system, suitable for upstream contribution |
| **Private Dashboard App** | Independent web application built with Dioxus 0.7 fullstack, receiving and displaying sensitive notifications |

**Push Trigger Mechanisms:**
- AI Agent event-driven (ZeroClaw agent responses, task completions)
- Scheduled tasks (cron job results, periodic reports)
- Self-use only (personal use, not multi-user SaaS)

**Data Sensitivity — Very High:**
- Financial data
- Credentials / passwords
- AI responses (may contain any type of sensitive information)
- Personal data

**Non-Functional Requirements:**
- **Security-first**: Dual-layer encryption (WebPush RFC 8291 + application-layer E2E)
- **Zero third-party dependency**: No Firebase SDK, OneSignal, Pusher — direct W3C Web Push Protocol (RFC 8030) with VAPID (RFC 8292)
- **Full Rust stack**: Dioxus 0.7.3 (WASM + Axum), ZeroClaw Channel trait, `web-push-core` / `web-push-server` (local `../web-push` workspace)
- **Privacy-preserving**: Browser Push Services (FCM/Mozilla Push) act as blind relays — only see ciphertext
- **Memory-safe secret handling**: Zeroize sensitive data after use

**Scale & Complexity:**

| Dimension | Rating | Reason |
|-----------|--------|--------|
| Security complexity | High | Dual-layer encryption, key management, sensitive data handling |
| Integration complexity | Medium | ZeroClaw Channel trait integration + WebPush protocol |
| Frontend complexity | Low-Medium | Personal-use Dashboard, no complex UI required |
| Infrastructure | Low | Self-hosted, single binary, localhost |
| Overall complexity | **Medium-High** | Security-driven complexity |

- Primary domain: Full-stack web (Rust)
- Complexity level: Medium-High
- Estimated architectural components: 6-8

### Technical Constraints & Dependencies

| Constraint | Impact |
|------------|--------|
| Web Push requires HTTPS | Development environment needs self-signed certs or localhost exception |
| Service Worker requires standalone JS file | Dioxus WASM cannot serve as SW directly; needs a JS bridge file |
| Browser Push Service unavoidable | FCM/Mozilla Push act as relay — encryption ensures they are blind forwarders |
| WASM cannot access filesystem directly | Sensitive keys must be handled via server functions or Web Crypto API |
| ZeroClaw Channel trait interface | Must follow ZeroClaw's trait-driven architecture style |

### Cross-Cutting Concerns Identified

1. **Key lifecycle management** — VAPID keys, E2E encryption keys, subscription management
2. **Service Worker integration** — Dioxus WASM and Service Worker are separate JS execution contexts requiring bridging
3. **Offline notification handling** — Queue and retry logic for pushes when browser is closed
4. **ZeroClaw compatibility** — Channel trait must follow ZeroClaw's deny-by-default allowlist pattern
5. **Secret zeroization** — Decrypted sensitive data must be securely wiped from memory

## Starter Template Evaluation

### Primary Technology Domain

Full-stack Web (100% Rust) — Dioxus 0.7 fullstack + ZeroClaw WebPush Channel

### Starter Options Considered

| Option | Description | Verdict |
|--------|-------------|---------|
| **A: `dx new` Bare-bones fullstack** | Minimal Dioxus project with Axum fullstack | ✅ Selected |
| B: `dx new` Jumpstart | Heavy scaffold with components/views | Over-scaffolded for security-specialized needs |
| C: Manual Cargo workspace | Full manual control | Loses dx CLI convenience without clear benefit |

### Selected Starter: Dioxus 0.7.3 Bare-bones Fullstack

**Rationale for Selection:**
- Minimal starting point allows security-first architecture without removing unnecessary scaffold
- ZeroClaw Channel is an independent crate outside Dioxus scope — starter choice doesn't affect it
- `dx` CLI provides development experience (hot-reload, bundling) without constraining architecture
- Service Worker JS bridge must be manually added regardless of starter choice

**Initialization Command:**

```bash
# Install Dioxus CLI
cargo install dioxus-cli

# Create project
dx new zeroclaw-dashboard
# Platform: Web | TailwindCSS: true | Fullstack: true

# Add local web-push dependency (../web-push workspace)
cd zeroclaw-dashboard
# In Cargo.toml, add:
#   web-push-core = { path = "../web-push/crates/core" }
#   web-push-server = { path = "../web-push/crates/server" }

# Add E2E encryption + security dependencies
cargo add chacha20poly1305 x25519-dalek zeroize argon2
cargo add rusqlite --features "bundled-sqlcipher"
cargo add serde --features "derive"
cargo add tokio --features "full"
cargo add jsonwebtoken
```

**Integration with `../web-push`:**

The existing `web-push` workspace at `../web-push/` provides:

| Crate | What it provides | How Dashboard uses it |
|-------|-----------------|----------------------|
| `web-push-core` | `PushService`, `SendRequest`, `NotificationPayload`, `Database`, VAPID management | Library dependency — Dashboard imports types and `PushService` directly |
| `web-push-server` | Axum HTTP API (`/api/v1/push`, `/api/v1/vapid`), MCP server, CLI | HTTP client mode — Dashboard can also call the running server's REST API |
| `sdk/` | `sw.js` (74 lines), `web-push-client.js` (38 lines) | Copy/adapt SDK files into Dashboard's `assets/` directory |

**Two integration modes (choose per use case):**
- **Library mode** (preferred for ZeroClaw Channel): Import `web-push-core` directly, call `PushService::send()` in-process
- **HTTP client mode** (for standalone Dashboard): Call `web-push-server`'s `/api/v1/push` endpoint over HTTP

**Architectural Decisions Provided by Starter:**

| Category | Decision |
|----------|----------|
| Language & Runtime | Rust stable + wasm32-unknown-unknown |
| Frontend Rendering | Dioxus RSX + WASM (CSR with hydration) |
| Backend Framework | Axum (embedded in Dioxus fullstack) |
| Styling Solution | TailwindCSS |
| Build Tooling | `dx` CLI (WASM bundling, asset optimization) |
| Project Structure | `src/main.rs` + `assets/` + `Dioxus.toml` |
| Development Experience | Hot-reload (RSX + experimental Rust hot-patching) |

**Verified Versions (as of 2026-02-23):**

| Technology | Version | Source |
|------------|---------|--------|
| Dioxus | 0.7.3 | crates.io (2026-01-17) |
| dioxus-cli (dx) | 0.7.3 | crates.io (2026-01-17) |
| web-push-core | 0.1.0 | Local workspace (`../web-push/crates/core`) |
| web-push-server | 0.1.0 | Local workspace (`../web-push/crates/server`) |
| web-push (upstream crate) | 0.11 | Used by web-push-core (isahc-client feature) |
| ZeroClaw | v0.1.6 | 2026-02-22 |

**Note:** Project initialization using this command should be the first implementation story. The `../web-push` workspace must be available at build time.

## Core Architectural Decisions

### Decision Priority Analysis

**Critical Decisions (Block Implementation):**
1. Dual-layer encryption architecture (WebPush + E2E)
2. Database + encrypted storage
3. Key management system
4. ZeroClaw Channel trait integration

**Important Decisions (Shape Architecture):**
5. Service Worker bridge design
6. Authentication mechanism

**Deferred Decisions (Post-MVP):**
- Multi-device subscription sync
- Notification priority/filtering rules
- Push notification grouping/batching optimization

### Data Architecture

**Decision: SQLite + SQLCipher (Full-Database Encryption)**

| Attribute | Value |
|-----------|-------|
| Database | SQLite via `rusqlite` |
| Encryption | SQLCipher via `bundled-sqlcipher` feature |
| Encryption scope | Full-database (all tables, indexes, WAL) |
| Key derivation | Argon2id(master_password, salt) → 256-bit DB key |
| Location | `~/.zeroclaw/dashboard.db` (encrypted) |

**Rationale:**
- Consistent with ZeroClaw's own SQLite memory backend
- Full-database encryption means even file-level theft reveals nothing
- Single-file portability — easy backup and migration
- `rusqlite` with `bundled-sqlcipher` compiles SQLCipher into the binary — zero external dependencies

**Two-Database Architecture:**

| Database | Library | Purpose | Encryption |
|----------|---------|---------|------------|
| Dashboard DB (`~/.zeroclaw/dashboard.db`) | `rusqlite` + SQLCipher | E2E keys, pairing state, notification history (ciphertext), subscriptions | Full-database (SQLCipher, Argon2id-derived key) |
| WebPush DB (`../web-push/data.db`) | `sqlx` + SQLite (via `web-push-core`) | VAPID keys, audit log | None (managed by web-push-core) |

The Dashboard DB stores sensitive data and is encrypted. The WebPush DB (managed by `web-push-core::Database`) stores only VAPID keys and audit logs — no notification content.

**Dashboard DB Schema Overview:**

```sql
-- Push subscriptions from browsers
CREATE TABLE subscriptions (
    id          TEXT PRIMARY KEY,        -- UUID
    endpoint    TEXT NOT NULL,           -- Browser push service URL
    p256dh      BLOB NOT NULL,          -- Client public key (RFC 8291)
    auth        BLOB NOT NULL,          -- Client auth secret (RFC 8291)
    created_at  INTEGER NOT NULL,       -- Unix timestamp
    last_used   INTEGER,                -- Last successful push
    user_agent  TEXT,                   -- Browser identifier
    active      INTEGER DEFAULT 1       -- Soft delete
);

-- Notification history (content stored encrypted)
CREATE TABLE notifications (
    id              TEXT PRIMARY KEY,
    e2e_ciphertext  BLOB NOT NULL,      -- XChaCha20 encrypted content
    e2e_nonce       BLOB NOT NULL,      -- 24-byte nonce
    category        TEXT NOT NULL,       -- 'financial' | 'credential' | 'ai_response' | 'personal'
    source          TEXT NOT NULL,       -- 'agent' | 'cron' | 'manual'
    sent_at         INTEGER NOT NULL,
    delivered       INTEGER DEFAULT 0,
    read_at         INTEGER
);

-- Key storage (encrypted by SQLCipher, but sensitive keys also individually wrapped)
CREATE TABLE keys (
    key_id      TEXT PRIMARY KEY,
    key_type    TEXT NOT NULL,           -- 'vapid' | 'e2e_private' | 'e2e_public'
    key_data    BLOB NOT NULL,          -- Key material
    created_at  INTEGER NOT NULL,
    expires_at  INTEGER,
    active      INTEGER DEFAULT 1
);

-- Pairing state
CREATE TABLE pairing (
    id          TEXT PRIMARY KEY,
    device_name TEXT NOT NULL,
    jwt_secret  BLOB NOT NULL,
    e2e_pubkey  BLOB NOT NULL,
    paired_at   INTEGER NOT NULL,
    last_seen   INTEGER
);
```

### Authentication & Security

**Decision: Pairing OTP + Short-Lived JWT**

**Pairing Flow (One-Time):**
```
ZeroClaw Gateway                          Dashboard Browser
      │                                         │
      │  1. zeroclaw channel bind-webpush        │
      │     → generates 6-digit OTP              │
      │     → displays in terminal               │
      │                                         │
      │         2. User enters OTP              │
      │◄────────────────────────────────────────│
      │                                         │
      │  3. Validate OTP                        │
      │  4. Exchange E2E X25519 public keys     │
      │  5. Generate JWT signing secret         │
      │  6. Store pairing in SQLCipher DB       │
      │                                         │
      │         7. Return JWT + refresh token   │
      │────────────────────────────────────────►│
      │                                         │
```

**Subsequent Connections:**
```
Dashboard                                 Gateway
      │                                         │
      │  1. Request with JWT (Authorization: Bearer)
      │────────────────────────────────────────►│
      │                                         │
      │  2. Validate JWT (1h expiry)            │
      │  3. Process request                     │
      │                                         │
      │  4. JWT expired → use refresh token (7d)│
      │────────────────────────────────────────►│
      │                                         │
      │  5. New JWT + new refresh token         │
      │◄────────────────────────────────────────│
```

**Security Properties:**
- JWT expiry: 1 hour (access), 7 days (refresh)
- Refresh tokens are single-use (rotation on each refresh)
- All tokens stored in memory only (never persisted in browser localStorage)
- Pairing can be revoked from ZeroClaw CLI: `zeroclaw channel unbind-webpush <device>`

**Decision: Dual-Layer Encryption Architecture**

**Layer 1 — WebPush RFC 8291 (Transport Encryption):**

| Property | Value |
|----------|-------|
| Standard | RFC 8291 (Message Encryption for Web Push) |
| Key exchange | ECDH on P-256 curve |
| Encryption | AES-128-GCM |
| Authentication | VAPID (RFC 8292) with EC P-256 |
| Implementation | `web-push-core` (local, wraps `web-push` 0.11 crate) |
| Protects against | Network eavesdropping, push service content inspection |

**Layer 2 — Application E2E Encryption (Content Encryption):**

| Property | Value |
|----------|-------|
| Algorithm | XChaCha20-Poly1305 |
| Key exchange | X25519 Diffie-Hellman (established during pairing) |
| Nonce | 24-byte random (safe to generate randomly per message) |
| Implementation | `chacha20poly1305` crate |
| Protects against | Compromised push service, server-side data breach, metadata analysis |

**Encryption Flow:**

```
Server (ZeroClaw WebPushChannel):
  plaintext = "Your BTC balance: $42,069.00"
  
  // Layer 2: Application E2E
  nonce_l2 = random_24_bytes()
  e2e_key  = x25519_shared_secret(server_private, browser_public)
  l2_ciphertext = xchacha20_poly1305_encrypt(e2e_key, nonce_l2, plaintext)
  l2_payload = nonce_l2 || l2_ciphertext
  
  // Layer 1: WebPush RFC 8291 (via web-push-core::PushService)
  // Build a SendRequest with l2_payload as the notification body
  let request = SendRequest {
      subscription: PushSubscription { endpoint, keys: SubscriptionKeys { p256dh, auth } },
      notification: NotificationPayload { title: "🔒", body: base64(l2_payload), .. },
      ttl: Some(86400), urgency: None,
  };
  push_service.send(&request, &vapid_pem, &contact).await?;

Browser Push Service (FCM / Mozilla Push):
  // Sees: Layer 1 encrypted blob
  // Cannot read: l2_payload (encrypted by Layer 1)
  // Cannot read: plaintext (encrypted by Layer 2 inside Layer 1)
  → Blind relay to Service Worker

Service Worker (sw.js):
  // Layer 1 auto-decrypted by browser Push API
  // Receives: l2_payload (nonce_l2 || l2_ciphertext)
  // Does NOT decrypt Layer 2
  // Shows generic notification: "🔒 New encrypted message"
  // Forwards l2_payload to Dioxus WASM via postMessage

Dioxus WASM App:
  // Receives l2_payload from Service Worker
  e2e_key = x25519_shared_secret(browser_private, server_public)
  plaintext = xchacha20_poly1305_decrypt(e2e_key, nonce_l2, l2_ciphertext)
  // Display plaintext in secure UI component
  // zeroize(plaintext) after rendering
```

### API & Communication Patterns

**Dashboard ↔ ZeroClaw Gateway API:**

All communication over localhost HTTPS (self-signed cert or tunnel).

| Endpoint | Method | Purpose | Auth |
|----------|--------|---------|------|
| `/api/webpush/pair` | POST | Initial OTP pairing | OTP |
| `/api/webpush/subscribe` | POST | Register push subscription | JWT |
| `/api/webpush/unsubscribe` | POST | Remove push subscription | JWT |
| `/api/webpush/keys` | GET | Fetch server E2E public key | JWT |
| `/api/webpush/keys/rotate` | POST | Trigger E2E key rotation | JWT |
| `/api/webpush/test` | POST | Send test notification | JWT |
| `/api/webpush/history` | GET | Fetch notification history (encrypted) | JWT |
| `/api/auth/refresh` | POST | Refresh JWT | Refresh Token |
| `/api/health` | GET | Health check | None |

**Error Handling Standard:**

```rust
#[derive(Serialize)]
struct ApiError {
    code: &'static str,       // Machine-readable: "SUBSCRIPTION_EXPIRED"
    message: String,           // Human-readable (never contains sensitive data)
    retry_after: Option<u64>,  // Seconds until retry (for rate limiting)
}
```

Error codes: Never leak internal state. Generic messages for auth failures.

**WebPush Delivery Flow:**

```
ZeroClaw Agent/Cron/Manual
        │
        ▼
  WebPushChannel.send(SendMessage)
        │
        ├── E2E encrypt content (Layer 2: XChaCha20-Poly1305)
        ├── For each active subscription:
        │     ├── Build web_push_core::SendRequest with E2E ciphertext as payload
        │     ├── Call web_push_core::PushService::send() (handles Layer 1 RFC 8291 + VAPID)
        │     ├── PushService handles AES-128-GCM encryption + HTTP POST to browser push endpoint
        │     ├── Handle 201 (success) / 404 (expired) / 429 (rate limit)
        │     └── Audit logged automatically by web-push-core::Database::log_send()
        └── Store notification in history (E2E ciphertext only, in dashboard's SQLCipher DB)
```

### Frontend Architecture

**Decision: Dioxus 0.7.3 Fullstack (WASM + Axum)**

**State Management:**
- Dioxus Signals (built-in reactive state)
- `Signal::global` for app-wide state (auth status, E2E key, notifications)
- No external state management crate needed

**Component Architecture:**

```
App
├── AuthGate (pairing/login flow)
│   ├── PairingForm (OTP input)
│   └── SessionManager (JWT lifecycle)
├── Dashboard (main view)
│   ├── NotificationList (decrypted notification feed)
│   │   └── NotificationCard (individual notification with category badge)
│   ├── PushStatus (subscription status, connectivity indicator)
│   └── SecurityPanel (key info, rotation controls)
├── Settings
│   ├── SubscriptionManager (manage push subscriptions)
│   ├── KeyRotation (trigger key rotation)
│   └── PairingManager (view/revoke paired devices)
└── ServiceWorkerBridge (JS interop for push events)
```

**Server Functions (Dioxus Fullstack):**

```rust
// Server functions compile to Axum endpoints automatically
#[server]
async fn register_subscription(sub: PushSubscription) -> Result<(), ServerFnError> {
    // Validate JWT from request context
    // Store subscription in SQLCipher DB
}

#[server]
async fn fetch_notification_history(page: u32) -> Result<Vec<EncryptedNotification>, ServerFnError> {
    // Return E2E ciphertext — decryption happens in WASM
}
```

**WASM ↔ JS Interop (for Service Worker):**

```rust
// In Dioxus WASM component
use web_sys::{ServiceWorkerContainer, MessageEvent};

fn use_push_listener() -> Signal<Option<Vec<u8>>> {
    let incoming = use_signal(|| None);
    
    use_effect(move || {
        // Register listener for Service Worker postMessage
        let navigator = web_sys::window().unwrap().navigator();
        let sw = navigator.service_worker();
        let closure = Closure::wrap(Box::new(move |event: MessageEvent| {
            let ciphertext: Vec<u8> = /* extract from event.data() */;
            incoming.set(Some(ciphertext));
        }) as Box<dyn FnMut(MessageEvent)>);
        sw.set_onmessage(Some(closure.as_ref().unchecked_ref()));
        closure.forget();
    });
    
    incoming
}
```

### Infrastructure & Deployment

**Decision: Self-Hosted, Single-Machine, Localhost-First**

| Property | Value |
|----------|-------|
| Hosting | Self-hosted (any Linux/macOS machine) |
| Network binding | `127.0.0.1` (localhost only by default) |
| External access | Via tunnel (Cloudflare Tunnel / Tailscale) when needed |
| TLS | Self-signed for localhost; tunnel handles public TLS |
| Process management | systemd user service or ZeroClaw `service install` |
| Monitoring | ZeroClaw's built-in `Observer` trait + `tracing` crate |
| Backup | SQLCipher DB file copy (encrypted at rest) |

**Deployment Architecture:**

```
┌──────────────────────────────────────────────────────────────────┐
│                         Your Machine                              │
│                                                                   │
│  ┌──────────────────┐  ┌───────────────────┐  ┌────────────────┐ │
│  │  ZeroClaw Daemon  │  │ web-push-server   │  │ Dioxus Dashboard│ │
│  │  (zeroclaw daemon)│  │ (../web-push)     │  │ (dx serve)     │ │
│  │                   │  │                   │  │                │ │
│  │  ┌──────────────┐│  │ /api/v1/push      │  │ Axum Server    │ │
│  │  │ WebPush      ││  │ /api/v1/vapid     │  │ (fullstack fn) │ │
│  │  │ Channel      ││──│ /api/v1/callback  │  │                │ │
│  │  │ (uses        ││  │ /health           │  │ Static Assets  │ │
│  │  │ web-push-core││  │                   │  │ (WASM+sw.js)   │ │
│  │  └──────────────┘│  │ SQLite: data.db   │  │                │ │
│  │                   │  │ (VAPID + audit)   │  │ SQLCipher:     │ │
│  │  ┌──────────────┐│  │                   │  │ dashboard.db   │ │
│  │  │ Other        ││  │ 127.0.0.1:3030    │  │ (E2E keys,     │ │
│  │  │ Channels     ││  │ (or in-process)   │  │  pairing,      │ │
│  │  │ (Telegram..) ││  │                   │  │  notif history) │ │
│  │  └──────────────┘│  └───────────────────┘  │                │ │
│  │                   │           ▲              │ 127.0.0.1:8443│ │
│  │  127.0.0.1:3000   │           │ HTTP or      │ (HTTPS)       │ │
│  └──────────────────┘           │ in-process   └────────────────┘ │
│                                  │ library call         │          │
│                                  └──────────────────────┘          │
│                                                                   │
│  ┌──────────────────┐                                              │
│  │  Cloudflare       │ (optional, for push service                │
│  │  Tunnel / Tailscale│  callback + remote access)                 │
│  └──────────────────┘                                              │
└──────────────────────────────────────────────────────────────────┘
         │
         ▼ (WebPush via browser push service)
┌──────────────────────────────────────────────────┐
│  Browser (Chrome / Firefox / Edge / Safari)       │
│  ├── Service Worker (sw.js, adapted from web-push SDK) │
│  ├── web-push-client.js (from ../web-push/sdk/)  │
│  ├── Dioxus WASM App (dashboard.wasm)            │
│  └── E2E decryption in WASM sandbox              │
└──────────────────────────────────────────────────┘
```

### Decision Impact Analysis

**Implementation Sequence:**

1. Project scaffolding (`dx new` + dependencies)
2. SQLCipher database setup + schema migration
3. VAPID key generation + key management module
4. ZeroClaw `WebPushChannel` trait implementation
5. Service Worker JS bridge (`sw.js`)
6. Dioxus Dashboard UI (pairing + subscription flow)
7. E2E encryption module (XChaCha20-Poly1305)
8. Notification history + decryption display
9. JWT authentication flow
10. Integration testing + security audit

**Cross-Component Dependencies:**

```
Key Management ──► WebPush Channel ──► Push Delivery
      │                                     │
      ▼                                     ▼
  SQLCipher DB ◄── Dashboard Server ──► Notification History
      │                │
      ▼                ▼
  Pairing State    JWT Auth
                       │
                       ▼
               Service Worker Bridge ──► WASM E2E Decryption
```

## Implementation Patterns & Consistency Rules

### Naming Conventions

| Scope | Convention | Example |
|-------|-----------|---------|
| Rust files | snake_case | `webpush_channel.rs` |
| Rust structs/enums | PascalCase | `WebPushChannel`, `SendMessage` |
| Rust functions/methods | snake_case | `encrypt_payload()` |
| Rust constants | SCREAMING_SNAKE_CASE | `MAX_PAYLOAD_SIZE` |
| Database tables | snake_case (plural) | `subscriptions`, `notifications` |
| Database columns | snake_case | `created_at`, `e2e_ciphertext` |
| API endpoints | kebab-case prefixed with `/api/` | `/api/webpush/subscribe` |
| JS files | kebab-case | `sw.js`, `push-bridge.js` |
| CSS classes | TailwindCSS utility classes | No custom class names |
| Config keys (TOML) | snake_case | `vapid_private_key_path` |
| Environment variables | SCREAMING_SNAKE_CASE with `ZCD_` prefix | `ZCD_MASTER_PASSWORD` |

### Error Handling Patterns

**Rust Server-Side:**

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DashboardError {
    #[error("Database error")]
    Database(#[from] rusqlite::Error),
    
    #[error("Encryption error")]
    Encryption(String),  // Never include key material in error messages
    
    #[error("WebPush delivery failed")]
    PushDelivery { endpoint: String, status: u16 },
    
    #[error("Authentication failed")]
    Auth(String),  // Generic message, never reveal which part failed
    
    #[error("Subscription not found")]
    SubscriptionNotFound,
}

// CRITICAL: impl for API responses — sanitize all errors
impl From<DashboardError> for ApiError {
    fn from(err: DashboardError) -> Self {
        match err {
            // Never expose internal details to client
            DashboardError::Database(_) => ApiError {
                code: "INTERNAL_ERROR",
                message: "An internal error occurred".into(),
                retry_after: Some(5),
            },
            DashboardError::Auth(_) => ApiError {
                code: "UNAUTHORIZED",
                message: "Authentication failed".into(),
                retry_after: None,
            },
            // ... other variants
        }
    }
}
```

**WASM Client-Side:**

```rust
// Decryption errors should show user-friendly messages
// NEVER display raw crypto errors to UI
match decrypt_notification(&ciphertext, &key) {
    Ok(plaintext) => show_notification(plaintext),
    Err(_) => show_error("Unable to decrypt message. Key may have rotated."),
}
```

### Security Patterns

**Pattern: Zeroize on Drop**

All types holding sensitive data MUST implement `Zeroize` + `ZeroizeOnDrop`:

```rust
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Zeroize, ZeroizeOnDrop)]
struct DecryptedContent {
    plaintext: Vec<u8>,
}

#[derive(Zeroize, ZeroizeOnDrop)]
struct E2ePrivateKey {
    key_bytes: [u8; 32],
}

// Usage: plaintext is automatically zeroed when dropped
{
    let content = decrypt(&ciphertext)?;
    render_to_ui(&content.plaintext);
} // content.plaintext is zeroed here
```

**Pattern: Never Log Sensitive Data**

```rust
// FORBIDDEN:
tracing::info!("Sending notification: {}", plaintext);
tracing::debug!("Key material: {:?}", private_key);

// CORRECT:
tracing::info!(notification_id = %id, category = %cat, "Notification sent");
tracing::debug!(key_id = %key_id, "Key loaded successfully");
```

**Pattern: Constant-Time Comparison for Secrets**

```rust
use ring::constant_time;

// FORBIDDEN:
if otp_input == expected_otp { ... }

// CORRECT:
if constant_time::verify_slices_are_equal(
    otp_input.as_bytes(),
    expected_otp.as_bytes()
).is_ok() { ... }
```

**Pattern: Subscription Endpoint Validation**

```rust
// ALWAYS validate push subscription endpoints before use
fn validate_endpoint(endpoint: &str) -> Result<(), DashboardError> {
    let url = Url::parse(endpoint)?;
    
    // Must be HTTPS
    if url.scheme() != "https" {
        return Err(DashboardError::InvalidEndpoint("HTTPS required"));
    }
    
    // Must be a known push service
    let allowed_hosts = [
        "fcm.googleapis.com",
        "updates.push.services.mozilla.com",
        "wns.windows.com",
        "web.push.apple.com",
    ];
    
    let host = url.host_str().ok_or(DashboardError::InvalidEndpoint("No host"))?;
    if !allowed_hosts.iter().any(|h| host.ends_with(h)) {
        return Err(DashboardError::InvalidEndpoint("Unknown push service"));
    }
    
    Ok(())
}
```

### Testing Patterns

| Test Type | Location | Framework | Purpose |
|-----------|----------|-----------|---------|
| Unit tests | Same file (`#[cfg(test)]`) | Built-in | Pure logic: encryption, key derivation, validation |
| Integration tests | `tests/` directory | `tokio::test` | DB operations, API endpoints, WebPush flow |
| WASM tests | `tests/wasm/` | `wasm-bindgen-test` | Service Worker bridge, decryption in WASM |
| E2E tests | `tests/e2e/` | Headless browser | Full pairing → subscribe → push → decrypt flow |

**Test Naming Convention:**

```rust
#[test]
fn test_{module}_{scenario}_{expected_outcome}() {
    // e.g., test_encryption_xchacha20_roundtrip_succeeds
    // e.g., test_auth_expired_jwt_returns_401
    // e.g., test_subscription_invalid_endpoint_rejected
}
```

**Crypto Test Pattern:**

```rust
#[test]
fn test_encryption_xchacha20_roundtrip_succeeds() {
    let key = generate_test_key();
    let plaintext = b"sensitive financial data";
    
    let (ciphertext, nonce) = encrypt(plaintext, &key).unwrap();
    
    // Ciphertext must differ from plaintext
    assert_ne!(&ciphertext[..], plaintext);
    
    // Roundtrip must recover plaintext
    let decrypted = decrypt(&ciphertext, &nonce, &key).unwrap();
    assert_eq!(&decrypted[..], plaintext);
}

#[test]
fn test_encryption_wrong_key_fails() {
    let key1 = generate_test_key();
    let key2 = generate_test_key();
    let plaintext = b"sensitive data";
    
    let (ciphertext, nonce) = encrypt(plaintext, &key1).unwrap();
    
    // Decryption with wrong key must fail
    assert!(decrypt(&ciphertext, &nonce, &key2).is_err());
}
```

### Dependency Rules

**Allowed Crate Categories:**

| Category | Allowed Crates | Rationale |
|----------|---------------|-----------|
| Crypto | `chacha20poly1305`, `x25519-dalek`, `argon2`, `zeroize` | RustCrypto ecosystem — audited, pure Rust |
| WebPush | `web-push-core` (local `../web-push/crates/core`) | Our own lib wrapping `web-push` 0.11 — `PushService`, VAPID, `SendRequest`, `Database`, audit log |
| WebPush Server | `web-push-server` (local `../web-push/crates/server`, optional) | HTTP API + MCP server — can be used as standalone push relay |
| Dashboard DB | `rusqlite` with `bundled-sqlcipher` | Dashboard's own encrypted DB for E2E keys, pairing, notification history |
| WebPush DB | `sqlx` + SQLite (via `web-push-core`) | Push server's DB for VAPID keys + audit log (separate from dashboard DB) |
| Serialization | `serde`, `serde_json` | Standard Rust serialization |
| Auth | `jsonwebtoken` | JWT creation/validation |
| Secrets | `zeroize` | Memory zeroing for sensitive data |
| UI | `dioxus` (with fullstack feature) | Chosen framework |
| Visualization | `workflow-viz` (local `workflow-viz/`) | Charts, node editor, workflow visualization — feature-gated |
| WASM interop | `web-sys`, `js-sys`, `wasm-bindgen` | Browser API access from WASM |
| Logging | `tracing`, `tracing-subscriber` | Structured logging (consistent with ZeroClaw) |
| Error handling | `thiserror`, `anyhow` | Error types (thiserror for libs, anyhow for apps) |

**Forbidden Patterns:**

- ❌ No `openssl` crate — use pure Rust crypto only
- ❌ No `localStorage` for secrets — use WASM memory + Signals only
- ❌ No `console.log` of any data that could be sensitive
- ❌ No `unwrap()` on crypto operations — always handle errors
- ❌ No third-party notification services (Firebase, OneSignal, etc.)
- ❌ No telemetry or analytics that transmits notification content

## Project Structure

```
zeroclaw-dashboard/
├── Cargo.toml                      # Workspace root
├── Dioxus.toml                     # Dioxus build configuration
├── tailwind.config.js              # TailwindCSS configuration
├── input.css                       # TailwindCSS input
│
├── assets/                         # Static assets served by Dioxus
│   ├── sw.js                       # Service Worker (push listener + postMessage bridge)
│   ├── push-bridge.js              # JS helper for WASM ↔ SW communication
│   ├── favicon.ico
│   └── manifest.json               # Web App Manifest (for PWA install)
│
├── src/
│   ├── main.rs                     # Dioxus app entry point + Axum server setup
│   │
│   ├── app.rs                      # Root App component + routing
│   │
│   ├── components/                 # Dioxus UI components
│   │   ├── mod.rs
│   │   ├── auth_gate.rs            # Pairing + login flow
│   │   ├── dashboard.rs            # Main dashboard view
│   │   ├── notification_list.rs    # Decrypted notification feed
│   │   ├── notification_card.rs    # Individual notification display
│   │   ├── push_status.rs          # Subscription status indicator
│   │   ├── security_panel.rs       # Key info + rotation controls
│   │   └── settings.rs             # Settings page
│   │
│   ├── server/                     # Server-only code (Axum + fullstack functions)
│   │   ├── mod.rs
│   │   ├── api.rs                  # REST API route handlers
│   │   ├── auth.rs                 # JWT validation middleware
│   │   ├── db.rs                   # SQLCipher database operations
│   │   └── migrations.rs           # Database schema migrations
│   │
│   ├── crypto/                     # Shared crypto module (compiles for both server + WASM)
│   │   ├── mod.rs
│   │   ├── e2e.rs                  # XChaCha20-Poly1305 encrypt/decrypt
│   │   ├── keys.rs                 # Key generation, derivation, X25519
│   │   └── zeroize_types.rs        # Zeroize-wrapped sensitive types
│   │
│   ├── webpush/                    # WebPush integration (delegates to ../web-push)
│   │   ├── mod.rs
│   │   ├── channel.rs              # ZeroClaw Channel trait impl (WebPushChannel)
│   │   │                           # Uses web_push_core::PushService for delivery
│   │   ├── subscription.rs         # Push subscription management (wraps web_push_core::models)
│   │   └── e2e_wrapper.rs          # Wraps Layer 2 E2E encryption around web-push-core SendRequest
│   │
│   ├── hooks/                      # Dioxus custom hooks
│   │   ├── mod.rs
│   │   ├── use_push_listener.rs    # Service Worker message listener
│   │   ├── use_auth.rs             # Authentication state hook
│   │   └── use_decrypt.rs          # Decryption hook with auto-zeroize
│   │
│   └── types/                      # Shared type definitions
│       ├── mod.rs
│       ├── notification.rs         # Notification types (encrypted + decrypted)
│       ├── subscription.rs         # Push subscription types
│       └── api.rs                  # API request/response types
│
├── tests/
│   ├── crypto_test.rs              # Encryption roundtrip + edge cases
│   ├── db_test.rs                  # SQLCipher operations
│   ├── webpush_test.rs             # WebPush message construction
│   ├── auth_test.rs                # JWT + pairing flow
│   └── wasm/
│       └── sw_bridge_test.rs       # Service Worker bridge in WASM
│
├── workflow-viz/                    # Visualization library crate (feature-gated)
│   ├── Cargo.toml                  # Features: charts, node-editor, workflow-integration, app, full
│   ├── src/
│   │   ├── lib.rs                  # Feature-gated module exports
│   │   ├── charts/                 # Feature: "charts" (egui_plot)
│   │   │   ├── mod.rs
│   │   │   ├── types.rs            # DataPoint, Series, ChartConfig
│   │   │   ├── line.rs             # LineChart widget
│   │   │   ├── bar.rs              # BarChart widget
│   │   │   └── scatter.rs          # ScatterPlot widget
│   │   ├── editor/                 # Feature: "node-editor" (egui-snarl)
│   │   │   ├── mod.rs
│   │   │   ├── types.rs            # PortType, PortDef
│   │   │   ├── node.rs             # WorkflowNode, NodeKind, NodeProperty
│   │   │   └── graph.rs            # WorkflowEditor (SnarlViewer impl)
│   │   └── integration/            # Feature: "workflow-integration" (workflow-engine bridge)
│   │       ├── mod.rs
│   │       └── convert.rs          # workflow_to_nodes, step_to_node, nodes_to_step_ids
│   └── examples/
│       └── demo.rs                 # Standalone eframe demo app (feature: "app")
│
└── zeroclaw-channel/               # Standalone crate for upstream contribution
    ├── Cargo.toml                  # Depends on web-push-core (path = "../../web-push/crates/core")
    │                               # + chacha20poly1305, x25519-dalek, zeroize for E2E layer
    ├── src/
    │   ├── lib.rs                  # pub mod exports
    │   ├── channel.rs              # impl Channel for WebPushChannel
    │   │                           # Delegates push delivery to web_push_core::PushService
    │   ├── config.rs               # WebPush channel config parsing
    │   └── e2e.rs                  # E2E encryption wrapper (Layer 2 on top of web-push-core)
    ├── tests/
    │   └── channel_test.rs         # Channel trait compliance tests
    └── README.md                   # Upstream contribution documentation
```

### File Responsibility Rules

| Directory | Responsibility | Compilation Target |
|-----------|---------------|-------------------|
| `src/components/` | UI rendering only — no business logic, no crypto | WASM |
| `src/server/` | Server-side only — DB, auth, API routing | Native (Axum) |
| `src/crypto/` | Pure crypto functions — no IO, no side effects | Both (WASM + Native) |
| `src/webpush/` | WebPush integration — delegates to `web-push-core` for delivery + VAPID | Native only |
| `src/hooks/` | Dioxus reactive hooks — bridge UI ↔ logic | WASM |
| `src/types/` | Type definitions — serializable, shared | Both |
| `zeroclaw-channel/` | Standalone ZeroClaw contribution | Native only |
| `workflow-viz/` | Charts, node-based workflow editor, workflow-engine bridge | Native (egui) |
| `workflow-viz/src/charts/` | Line, bar, scatter chart widgets via egui_plot | Native (egui) |
| `workflow-viz/src/editor/` | Interactive node graph editor via egui-snarl | Native (egui) |
| `workflow-viz/src/integration/` | Convert between WorkflowDef ↔ visual node graph | Native (egui) |
| `assets/` | Static JS/CSS — minimal, no sensitive logic | Browser JS |

### Conditional Compilation Rules

```rust
// Server-only code
#[cfg(feature = "server")]
mod server;

// WASM-only code  
#[cfg(feature = "web")]
mod hooks;

// Shared code (crypto, types) — no cfg gates
mod crypto;
mod types;
```

### Service Worker Contract (`sw.js`)

**Base:** Adapted from `../web-push/sdk/sw.js` (74 lines) + `web-push-client.js` (38 lines).

The existing `../web-push/sdk/sw.js` handles push events, notification display with action buttons (open_url + callback), and notification click routing. For the Dashboard, we adapt it with an **E2E security overlay**:

**Adaptation strategy:**
1. Copy `../web-push/sdk/sw.js` and `web-push-client.js` into `assets/`
2. Modify the `push` event handler to treat the payload as E2E ciphertext
3. Show a generic notification title (never display decrypted content in SW)
4. Forward E2E ciphertext to Dioxus WASM app via `postMessage`

```javascript
// sw.js — Adapted from ../web-push/sdk/sw.js
// Key change: payload is E2E-encrypted, so SW shows generic notification
// and forwards ciphertext to WASM for decryption

self.addEventListener("push", (event) => {
  if (!event.data) return;

  // The payload from web-push-core is JSON, but the body contains
  // base64-encoded E2E ciphertext (Layer 2)
  let payload;
  try {
    payload = event.data.json();
  } catch {
    payload = { title: "Notification", body: event.data.text() };
  }

  // Show generic notification — NEVER display the E2E-encrypted body
  const options = {
    body: "New encrypted message received",
    icon: payload.icon || "/favicon.ico",
    tag: "zclaw-push",
    requireInteraction: true,
    data: {
      e2eCiphertext: payload.body,  // E2E ciphertext passed via data
      originalPayload: payload,
    },
  };

  event.waitUntil(
    Promise.all([
      self.registration.showNotification("🔒 ZeroClaw Dashboard", options),
      // Forward E2E ciphertext to all WASM clients
      self.clients.matchAll({ type: "window" }).then((clients) => {
        clients.forEach((client) => {
          client.postMessage({
            type: "PUSH_RECEIVED",
            e2eCiphertext: payload.body,
            metadata: { tag: payload.tag, icon: payload.icon },
          });
        });
      }),
    ])
  );
});

self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(
    self.clients.matchAll({ type: "window" }).then((clients) => {
      if (clients.length > 0) {
        return clients[0].focus();
      }
      return self.clients.openWindow("/");
    })
  );
});
```

**`web-push-client.js`** — Reuse directly from `../web-push/sdk/web-push-client.js`:
- `registerServiceWorker(swPath)` — Register SW
- `subscribe(registration, vapidPublicKey)` — Subscribe to push (returns subscription JSON)
- `unsubscribe(registration)` — Unsubscribe
- `getSubscription(registration)` — Get current subscription
- `urlBase64ToUint8Array(base64String)` — VAPID key conversion helper

**Service Worker Rules:**
- ❌ NEVER import crypto libraries in SW
- ❌ NEVER decrypt E2E content in SW
- ❌ NEVER include decrypted text in notification body/title
- ❌ NEVER store data in SW scope (no IndexedDB, no Cache API for sensitive data)
- ✅ ONLY forward E2E ciphertext via postMessage to WASM
- ✅ ONLY show generic notification text ("New encrypted message received")
- ✅ Reuse `web-push-client.js` subscription helpers from `../web-push/sdk/`

## Architecture Decision Record Summary

| # | Decision | Choice | Key Technology | Rationale |
|---|----------|--------|----------------|-----------|
| 1 | Database | SQLite + SQLCipher | `rusqlite` + `bundled-sqlcipher` | Full-DB encryption, consistent with ZeroClaw, single-file |
| 2 | Transport Encryption (L1) | WebPush RFC 8291 | `web-push-core` (wraps `web-push` 0.11) | W3C standard, no third-party, reuses our existing web-push lib |
| 3 | Content Encryption (L2) | XChaCha20-Poly1305 | `chacha20poly1305` | 24-byte nonce safety, WASM-friendly, no HW dependency |
| 4 | Key Exchange | X25519 DH | `x25519-dalek` | Modern, fast, small keys |
| 5 | Key Derivation | Argon2id | `argon2` | Memory-hard, side-channel resistant |
| 6 | Service Worker | Thin JS + postMessage | `sw.js` (< 50 lines) | Minimal attack surface, decrypt in WASM only |
| 7 | ZeroClaw Integration | Channel trait impl | `WebPushChannel` | Follows trait-driven architecture |
| 8 | Authentication | OTP Pairing + JWT | `jsonwebtoken` | Consistent with ZeroClaw pairing model |
| 9 | Frontend | Dioxus 0.7.3 Fullstack | Dioxus + Axum + WASM | Full Rust stack, type-safe server functions |
| 10 | Secret Handling | Zeroize on Drop | `zeroize` | Memory-safe secret lifecycle |
| 11 | Hosting | Self-hosted, localhost-first | systemd / ZeroClaw service | Privacy-preserving, no cloud dependency |
| 12 | Logging | Structured tracing | `tracing` | Never log sensitive data |

---

*Architecture document completed on 2026-02-23 by Jack (user) and Architect Agent (facilitator). All decisions confirmed collaboratively.*

