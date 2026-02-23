# Story 1.1: Initialize Dioxus Project from Starter Template

Status: ready-for-dev

## Story

As a developer,
I want to initialize the project using Dioxus 0.7.3 bare-bones fullstack template,
so that I have a clean starting point with Axum server and WASM frontend configured.

## Acceptance Criteria (AC)

1. **Dioxus.toml** is configured for fullstack mode with `default_platform = "fullstack"`
2. **src/main.rs** has Dioxus fullstack entry point with Axum server setup and WASM client
3. **tailwind.config.js** and **input.css** are present for TailwindCSS integration
4. **assets/** directory contains static files (favicon, manifest.json, sw.js)
5. Project compiles successfully with `dx build` (both server and WASM targets)
6. Project directory structure matches Architecture document:
   - `src/components/` for UI components
   - `src/server/` for server-only code (`#[cfg(feature = "server")]`)
   - `src/crypto/` for shared crypto logic
   - `src/webpush/` for WebPush integration (server-only)
   - `src/hooks/` for Dioxus hooks (web-only)
   - `src/types/` for shared types
7. **../web-push** workspace dependency resolves correctly

## Current State Assessment

> **CRITICAL: This project is ALREADY substantially implemented.** The `dx new` scaffolding happened in a prior session. Most of Epic 1 (and significant parts of Epics 2-6) are already coded. This story's tasks are primarily **verification and gap-filling**, not greenfield implementation.

### What Already Exists

| Artifact | Status | Location |
|----------|--------|----------|
| Cargo.toml | ✅ Complete | `/Cargo.toml` — all deps configured (dioxus 0.7, crypto, DB, auth, WASM) |
| Dioxus.toml | ⚠️ Gap | `/Dioxus.toml` — missing `default_platform = "fullstack"` |
| tailwind.config.js | ✅ Complete | `/tailwind.config.js` — content paths configured |
| input.css | ✅ Complete | `/input.css` — Tailwind directives present |
| assets/ | ⚠️ Partial | Has `sw.js`, `web-push-client.js` — missing `favicon.ico`, `manifest.json` |
| src/main.rs | ✅ Complete | Full Axum server with API routes, OTP pairing, DB init |
| src/components/ | ✅ Complete | auth_gate, dashboard, notification_card/list, push_status, security_panel, settings |
| src/crypto/ | ✅ Complete | e2e (XChaCha20), keys (X25519) |
| src/hooks/ | ✅ Complete | use_auth, use_decrypt, use_push_listener |
| src/server/ | ✅ Complete | API routes, database, pairing logic |
| src/webpush/ | ✅ Complete | WebPush integration |
| src/types/ | ✅ Complete | api, notification, subscription |
| ../web-push | ✅ Available | Sibling directory with crates/core |

### Identified Gaps

1. **Dioxus.toml** — missing `default_platform = "fullstack"` field (DX CLI needs this for fullstack mode detection)
2. **assets/favicon.ico** — not present (standard web app requirement)
3. **assets/manifest.json** — not present (Architecture calls for PWA Web App Manifest)
4. **Build verification** — `dx build` has not been confirmed in this workflow

## Tasks / Subtasks

- [ ] Task 1: Fix Dioxus.toml configuration (AC: #1)
  - [ ] Add `default_platform = "fullstack"` to `[application]` section
  - [ ] Verify `asset_dir = "assets"` is correct
  - [ ] Verify `watch_path` includes both `src` and `assets`
- [ ] Task 2: Fill assets/ gaps (AC: #4)
  - [ ] Add `favicon.ico` (simple lock icon or ZeroClaw logo, 32x32 + 16x16)
  - [ ] Add `manifest.json` for PWA:
    ```json
    {
      "name": "ZeroClaw Dashboard",
      "short_name": "ZeroClaw",
      "start_url": "/",
      "display": "standalone",
      "background_color": "#1e293b",
      "theme_color": "#3b82f6",
      "icons": [{"src": "/favicon.ico", "sizes": "32x32", "type": "image/x-icon"}]
    }
    ```
  - [ ] Verify `sw.js` and `web-push-client.js` are present (already confirmed)
- [ ] Task 3: Verify project compiles (AC: #5, #7)
  - [ ] Run `dx build` and confirm zero errors
  - [ ] If `dx` CLI not installed: `cargo install dioxus-cli@0.7.3`
  - [ ] Verify `cargo check --features server` succeeds (server target)
  - [ ] Verify `cargo check --features web` succeeds (WASM target — requires `wasm32-unknown-unknown` target)
  - [ ] Confirm `../web-push/crates/core` path dependency resolves
- [ ] Task 4: Verify module structure matches Architecture (AC: #6)
  - [ ] Confirm `src/components/mod.rs` exists
  - [ ] Confirm `src/server/mod.rs` exists with `#[cfg(feature = "server")]` gating
  - [ ] Confirm `src/crypto/mod.rs` exists (shared, no cfg gate)
  - [ ] Confirm `src/webpush/mod.rs` exists (server-only)
  - [ ] Confirm `src/hooks/mod.rs` exists (web-only, `#[cfg(feature = "web")]`)
  - [ ] Confirm `src/types/mod.rs` exists (shared, no cfg gate)
  - [ ] Confirm `src/main.rs` imports all modules with correct conditional compilation

## Dev Notes

### Architecture Compliance

**Cargo.toml Feature Flags** (already correctly implemented):
```toml
[features]
default = []
server = ["dioxus/server", "dep:axum", "dep:tokio", "dep:dioxus-cli-config",
          "dep:rusqlite", "dep:web-push-core", "dep:tracing-subscriber"]
web = ["dioxus/web", "dep:web-sys", "dep:wasm-bindgen", "dep:js-sys", "dep:gloo-timers"]
```

**Conditional Compilation Pattern** (from Architecture):
```rust
#[cfg(feature = "server")] mod server;
#[cfg(feature = "server")] mod webpush;
// crypto and types: no cfg gate (shared)
```

**Dioxus 0.7.3 Specifics**:
- Latest stable release (2026-01-17)
- Use `dioxus = "0.7"` in Cargo.toml (auto-pulls latest 0.7.x patch)
- Known issue: `dx new` workspace template fails with fullstack ([#4230](https://github.com/DioxusLabs/dioxus/issues/4230)) — does not affect this project (uses bare-bones)
- Known issue: template Cargo.toml references dioxus 0.5 — must manually update to 0.7 (already done here)
- 0.7.3 adds improved Tailwind v3/v4 detection

**TailwindCSS Integration**:
- `input.css` at project root with `@tailwind base/components/utilities`
- `tailwind.config.js` scanning `./src/**/*.{rs,html}` and `./assets/**/*.html`
- DX auto-runs Tailwind CLI if detected — no manual `npx tailwindcss` needed during `dx serve`
- Tailwind output goes to `assets/tailwind.css` (auto-generated)

### Project Structure Notes

- **NOT a Cargo workspace** — root Cargo.toml is a single package `zeroclaw-dashboard`
- `workflow-engine/` and `workflow-viz/` are independent sibling crates, not workspace members
- `../web-push` is an external sibling directory with its own workspace

### MUST NOT

- Do NOT re-run `dx new` — the project is already initialized
- Do NOT restructure Cargo.toml features — they are correctly configured
- Do NOT add dependencies — Story 1.2 covers that (and they're already added)
- Do NOT modify `src/main.rs` server setup — it's already fully wired
- Do NOT touch `src/server/`, `src/crypto/`, `src/components/` — they're implemented

### References

- [Source: _bmad/docs/architecture.md#Starter Template Evaluation] — Dioxus 0.7.3 bare-bones selection rationale
- [Source: _bmad/docs/architecture.md#Initialization Command] — Full init command sequence
- [Source: _bmad/docs/architecture.md#Project Structure] — Directory layout spec
- [Source: _bmad/docs/architecture.md#Conditional Compilation Rules] — Feature flag patterns
- [Source: _bmad/docs/architecture.md#Service Worker Contract] — sw.js spec (adapted from ../web-push/sdk/)
- [Source: _bmad/docs/epics.md#Story 1.1] — Original acceptance criteria

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
