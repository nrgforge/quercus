# ADR-001: Tauri v2 as Desktop Shell

**Status:** Accepted

## Context

Quercus must run on Windows, macOS, and Linux. The research evaluated Electron (used by LivePlay) and Tauri as cross-platform desktop frameworks. The audio engine lives in Rust (see ADR-002), so the backend language is already Rust. Tauri v2 is a Rust-native desktop framework that renders UI in the platform's webview (WebView2 on Windows, WebKit on macOS, WebKitGTK on Linux).

LivePlay's Electron approach bundles a full Chromium instance, producing substantially larger binaries. Tauri leverages the OS-provided webview, producing significantly smaller binaries.

## Decision

Use Tauri v2 as the desktop application shell. The frontend UI runs in Tauri's webview. The audio engine and all playback state live in Rust, exposed to the frontend via Tauri commands (for actions like GO, Panic, Fade) and Tauri Channels (for streaming playback state back to the UI at 30Hz).

## Consequences

**Positive:**
- Single language (Rust) for the backend — audio engine and Tauri commands share the same process
- Smaller bundle size than Electron
- Tauri v2 Channels provide a streaming mechanism suitable for real-time playback state updates

**Negative:**
- Webview rendering varies across platforms (WebKit vs. WebView2 vs. WebKitGTK) — CSS/layout inconsistencies are possible
- Tauri's ecosystem is smaller than Electron's — fewer community plugins and examples
- Debugging webview issues requires platform-specific tooling

**Neutral:**
- Frontend framework choice (Vue, Svelte, React, SolidJS) is deferred to the ARCHITECT phase — Tauri is agnostic
