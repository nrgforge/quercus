# Quercus: An Open-Source Theater Sound Cueing Engine
*2026-03-23*

## Abstract

This essay investigates the feasibility and design of Quercus, a cross-platform, open-source theater sound cueing application. Four questions were explored through web research and codebase analysis: (1) what audio features theater sound operators consider essential, using QLab as the gold standard; (2) what open-source alternatives exist and where they fall short; (3) what audio engine stack best supports reliable, low-latency theater playback in a cross-platform desktop application; and (4) whether multi-speaker Bluetooth routing is viable for site-specific theater. The research confirms a well-documented gap in the open-source landscape — no existing project combines cross-platform support, open-source licensing, a proper sequential cueing model, and reliable audio performance. The recommended architecture is a Tauri v2 desktop application with a Rust audio backend built on kira (playback engine), Symphonia (format decoding), and CPAL (audio I/O), with a trait-based output abstraction designed for future multi-device routing.

## The Problem: QLab's Shadow

QLab, developed by Figure 53, is the de facto standard for theatrical sound cueing. It runs exclusively on macOS. Its audio license costs $499; a full bundle runs over $900. A free tier exists but is limited to stereo-only playback with no multi-output routing.

This creates a practical problem for every theater that does not own a Mac. Community theaters, schools, touring companies, and international venues that standardize on Windows or Linux face an uncomfortable choice: buy a Mac solely for sound playback, pay for proprietary Windows alternatives like Show Cue System ($62-$268), or use free but limited tools like MultiPlay that carry single-developer sustainability risk and platform lock-in.

The problem is not that theater sound cueing is technically difficult. The problem is that no one has built the obvious open-source solution.

## What Operators Actually Need

QLab's feature set defines what theater sound operators expect. Not all of it is essential for a first version, but understanding the full picture clarifies where the floor sits.

### The Non-Negotiable Core

**Sequential cue list with a GO button.** This is the fundamental interaction model. The operator sees an ordered list of cues. Pressing GO (spacebar or a physical button) fires the next cue and advances the pointer. Everything else in the application exists to support this interaction. An application without a sequential GO stack is a media player, not a cueing system.

**Timing orchestration.** Cues must support three continue modes: *Do Nothing* (wait for the next GO press), *Auto-Continue* (fire the next cue after a configurable delay), and *Auto-Follow* (fire the next cue when the current one finishes). Pre-wait delays (time between trigger and action) and post-wait delays (time between action and auto-continue) enable complex timed sequences from a single GO press. This is how an operator fires a thunder crack, waits two seconds, starts rain ambience, and fades in wind — all from one button press.

**Fade cues with configurable curves.** A fade cue targets a running sound and smoothly transitions its volume (or other parameters) over a specified duration. QLab supports S-curve, linear, parametric, and custom curve shapes. The fade must execute independently of the UI frame rate — it must be sample-accurate on the audio thread.

**Simultaneous playback.** Theater sound is inherently layered. Background ambience, music underscore, spot effects, and dialogue reinforcement may all play concurrently. The engine must mix an arbitrary number of simultaneous sounds without degradation.

**Panic / Stop All.** A single key (Escape in QLab) must immediately stop all playing audio, with a configurable fade-out duration. A second press during the fade forces a hard stop. This must work unconditionally — regardless of application state, modal dialogs, or focus.

### The Essential Organizational Layer

**Group cues** serve as containers. QLab groups support four modes: sequential (children play one at a time with internal GO advancement), simultaneous (all children fire at once), playlist (sequential auto-play with optional crossfade), and randomize (fire a random child). Groups are the primary organizational unit for scenes, acts, and complex moments.

**Cue coloring and notes.** Operators use color-coded rows and per-cue notes fields to navigate long cue lists during a live show. The standing-by cue's notes are displayed prominently — this is how stage managers communicate instructions to the sound operator within the software itself.

**Edit Mode vs. Show Mode.** A protective mode that prevents accidental edits during performance. In QLab, Show Mode locks the workspace so that only playback controls are active.

**Trim, loop, and non-destructive editing.** Start and end points within an audio file must be adjustable without modifying the original file. Loop with play count or infinite repeat, and the ability to exit a loop gracefully during live performance (QLab's "devamp" feature), are standard expectations.

**Self-contained save format.** A project file must bundle all referenced media so the show can be transferred to a different machine without broken file references.

### Features That Can Wait

Multi-output matrix routing, AudioUnit/VST effects processing, MIDI and OSC control, spatial audio, scripting, and network cue synchronization are all present in QLab but are power-user features that extend beyond the core cueing workflow. A viable first version can defer all of these.

## The Open-Source Landscape

### What Exists

**Linux Show Player (LiSP)** is the closest open-source analog to QLab. Built in Python with GStreamer and PyQt, it offers sequential cue lists, a cart layout, pre/post-wait timing, real-time audio effects, MIDI/OSC support, and concurrent playback. It is actively maintained (v0.6.5, April 2025) with 284 GitHub stars. Its sole disqualifying limitation is platform: Linux only.

**LivePlay** is a newer entry (created October 2025, AGPL-3.0) built with Electron, Vue 3, and Howler.js. It is cross-platform (Windows, macOS, Linux) and provides a hierarchical cue list, groups, a cart player, audio ducking, fade-in/fade-out, drag-and-drop, and waveform display. A codebase analysis revealed significant gaps for theater use: no sequential GO-stack model (the operator must click individual play buttons), no pre-wait/post-wait/auto-follow timing, no audio preloading (indeterminate first-trigger latency of 50-200ms), `setTimeout`-based scheduling that drifts relative to the audio clock, and zero test coverage. Its Howler.js audio engine is configured to use HTML5 Audio elements rather than the Web Audio API, which in its current form precludes access to precise timing, real-time metering, and multi-output routing. This is a configuration choice rather than a permanent constraint, but changing it would require deep modifications to the audio engine.

**Show Cue System (SCS)** is the most-recommended Windows alternative in theater forums but is proprietary and paid ($62-$268). **MultiPlay** is the go-to free Windows option but is closed-source, Windows-only, and maintained by a single developer. **SoundShow** offers cross-platform support at a low price point (free core, EUR 45 Pro) but is not open source.

Several abandoned or minimal open-source projects exist — ShowQ (last commit 2020), Soundclip (never released), Open-Show-Cue (browser-based proof-of-concept, 2026), QPlayer (Windows-only) — none of which address the gap.

### The Structural Gap

No existing project simultaneously provides: cross-platform support (Windows, macOS, Linux), open-source licensing, a sequential cueing model with GO-button advancement, timing orchestration (auto-continue, auto-follow, pre/post-wait), reliable low-latency audio playback, and a UI accessible to non-technical operators.

Forum discussions on ControlBooth, Blue-Room, and theater tech communities confirm that operators have been asking for this combination for years. The most common advice for someone who cannot use QLab remains: "borrow a Mac."

## The Audio Engine Decision

The most consequential technical decision for a theater cueing application is where audio processing lives and what library drives it. Seven options were evaluated against the requirements: cross-platform support, sub-50ms trigger-to-sound latency, 10+ simultaneous tracks, per-track volume and smooth fade curves, broad format support (WAV, MP3, OGG, FLAC, AAC, AIFF), and future extensibility to multi-output routing.

### Why Not Web Audio?

A Tauri application renders its UI in a platform webview (WebKit on macOS, WebView2/Chromium on Windows, WebKitGTK on Linux). The Web Audio API is available in this context, and LivePlay's Howler.js approach demonstrates the pattern. However, Web Audio in a desktop webview introduces measurable trigger-to-sound latency — community benchmarks report 30-80ms on Windows depending on audio stack configuration, well above the ~10ms threshold at which delay becomes perceptible for tight cue timing. It offers no programmable multi-output device routing without user-interaction permission flows, and has documented reliability issues under production load (AudioWorklet glitching, garbage collection pauses).

### The Rust Audio Stack

The Rust audio ecosystem has matured to the point where a pure-Rust audio engine is viable for production use:

**CPAL** (Cross-Platform Audio Library) provides low-level audio I/O, abstracting WASAPI on Windows, CoreAudio on macOS, and ALSA/JACK/PipeWire on Linux. It achieves sub-5ms latency with ASIO or JACK backends, and approximately 10ms in standard shared mode. It can enumerate and open streams to multiple audio devices simultaneously, which is the foundation for future multi-output routing.

**Symphonia** is a pure-Rust audio decoder supporting WAV, MP3, OGG/Vorbis, FLAC, AAC, AIFF, Opus, and more, with performance generally comparable to FFmpeg for common codecs on typical hardware (benchmarks range from 0.45x to 1.51x depending on codec and architecture). It eliminates the need for C library dependencies (no FFmpeg, no libsndfile) and covers every format a theater sound operator would encounter.

**kira** is a game audio library designed for precisely timed, layered audio. Its architecture aligns remarkably well with theater cueing requirements:

- A **lock-free command queue** ensures the audio thread never blocks waiting for application code. A slow UI frame, a blocked IPC call, or a garbage collection pause in the webview cannot cause an audio dropout. This is the single most important reliability property for live performance.
- A **built-in tween system** executes volume, pan, and playback-rate changes on the audio thread with sample-level accuracy. A theater fade is expressed as a single call — `sound_handle.set_volume(target, Tween { duration, easing })` — rather than a polling loop from a timer thread.
- A **sub-track mixer** allows sounds to route to named groups (e.g., "house," "monitors," "effects") with independent volume and effects chains. Within a single audio device this provides logical routing; true multi-device routing would require multiple `AudioManager` instances, each bound to a different CPAL device. The sub-track model is nonetheless the right internal abstraction to build toward that capability.
- A **clock system** supports beat-synchronized scheduling, which could support complex musical underscores in future versions.

kira uses CPAL for audio I/O and Symphonia for decoding. The entire stack is pure Rust with no C dependencies.

**rodio**, a simpler alternative built on the same CPAL/Symphonia foundation, was evaluated as a fallback. It provides convenient `Sink`-based playback with unlimited simultaneous sounds but lacks kira's tween system, mixer architecture, and lock-free guarantees. Starting with rodio and migrating to kira later is a viable de-risk strategy if kira's API proves overly complex for the MVP.

### Tauri Integration

In this architecture, audio lives entirely in the Rust backend. The frontend sends commands (play, stop, fade) via Tauri's IPC invoke mechanism (sub-millisecond for small payloads on macOS; somewhat higher on Windows). Real-time state (playback position, levels) flows back via Tauri v2 Channels — a streaming mechanism designed for high-throughput binary data, unlike the event system which is not optimized for low-latency updates. A 30Hz aggregated state update (all active cue states in one message) provides smooth progress bars and VU meters without saturating the IPC bridge.

## Multi-Speaker Routing: A Design Consideration

An investigation into multi-speaker Bluetooth routing for site-specific theater revealed a fundamental protocol constraint: Bluetooth A2DP supports only one reliable audio stream per physical radio adapter. Multiple USB Bluetooth dongles (~$10 each) work around this on Linux (PipeWire) and macOS (CoreAudio), though Windows is unreliable due to its single Bluetooth stack conflicting with multiple adapters. Regardless of platform, Bluetooth latency remains 100-300ms with significant jitter (±100-200ms), making it unsuitable for cues tightly synchronized to stage action.

For site-specific work requiring independent audio streams to multiple portable speakers, **Snapcast** — an open-source WiFi-based synchronized audio system — is a more capable solution. Raspberry Pi nodes (~$15 each) act as network audio endpoints with configurable buffer latency (typically 20-100ms) and sub-millisecond inter-client synchronization, controllable via a JSON-RPC WebSocket API.

The architectural implication is that output routing should be abstracted behind a trait from the start:

- `CpalDevice` — local audio output (covers the default single-output case and multi-dongle Bluetooth)
- `Snapcast` — network audio nodes for site-specific multi-speaker setups
- Future transports as the ecosystem evolves (Auracast, OSC endpoints, etc.)

Each speaker carries a per-device latency offset for compensation. The cue engine routes to named speakers; the transport layer handles delivery. This abstraction costs almost nothing to establish early and avoids coupling the core cueing logic to any specific output technology.

## The Approach

Quercus should be built as a Tauri v2 desktop application with the following architecture:

**Backend (Rust):** kira as the playback engine, Symphonia for format decoding, CPAL for audio I/O. The backend owns all audio state: the cue stack, timing engine, active playback, and fade automation. A trait-based output abstraction allows future multi-device routing without redesigning the core.

**Frontend (TypeScript):** A web-based UI rendered in Tauri's webview, providing the cue list, GO button, properties panel, waveform display, and active cues dashboard. The specific framework (Vue, Svelte, React, SolidJS) is a secondary decision that does not affect the audio architecture.

**MVP scope:** Sequential cue list with GO-button advancement. Audio cues with play, pause, stop, volume, trim, and loop. Fade cues with configurable duration and curve. Pre-wait, post-wait, auto-continue, and auto-follow timing. Group cues (sequential and simultaneous modes). Panic/stop-all. Drag-and-drop audio file import. Cue coloring and notes. Self-contained project save format. Edit Mode and Show Mode.

**Deferred:** Multi-output routing, MIDI/OSC control, audio effects processing, spatial audio, scripting, video cues, network synchronization.

This scope is sufficient to run a community theater production. It addresses the most critical dimension of the structural gap identified in the open-source landscape — no existing open-source project provides cross-platform support with a proper sequential GO-stack cueing model and reliable audio performance. The broader gap also includes multi-output routing, MIDI/OSC control, and polished UX for non-technical operators; these remain goals for subsequent versions.
