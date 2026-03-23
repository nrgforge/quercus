# Research Log: Quercus

## Question 1: What does QLab's audio feature set include, and what do theater sound operators consider non-negotiable?

**Method:** Web search (QLab 5 documentation, cookbook, community resources)

**Findings:**

QLab is the de facto standard for theater cueing (macOS only). Its audio feature set defines what operators expect. The essential features break down into:

**Cue list management:**
- Sequential cue list with arbitrary cue numbering (text, decimal, any string)
- Multiple cue lists per workspace
- Group cues as organizational containers (sequential, simultaneous, playlist, randomize modes)
- Memo cues for non-playing notes/section dividers
- Cue coloring for visual organization

**Playback model:**
- Single GO button (spacebar) advances and fires the next cue
- Panic (Escape key, always available) — configurable fade-out, second press = hard stop
- Active Cues panel showing all running cues with per-cue pause/panic/progress
- Edit Mode vs. Show Mode (prevents accidental edits during performance)

**Timing and sequencing:**
- Pre-wait (delay before cue action starts)
- Post-wait (delay before auto-continuing to next cue)
- Three continue modes per cue: Do Nothing (wait for GO), Auto-Continue, Auto-Follow
- Wait cues (hold sequence for specified duration)
- Timeline editor for simultaneous groups (visual staggering)

**Audio specifics:**
- Per-cue volume, crosspoint matrix mixer (channel-to-output routing)
- Fade cues with four curve shapes (S-curve, linear, parametric, custom)
- "Stop target when done" option on fades
- Trim (start/end points) within files — non-destructive
- Playback rate adjustment (with optional pitch preservation)
- Loop with play count or infinite, per-slice looping within a file
- Devamp cues (exit a loop gracefully during live performance)
- AudioUnit effects per-cue, per-output, per-device

**Output routing:**
- Audio output patches (abstraction layer between cues and physical devices)
- Full crosspoint matrix — any cue output to any device output
- Up to 128 channels, supports Core Audio, Dante, AVB

**File handling:**
- WAV, AIFF, CAF, MP3, AAC, FLAC via Core Audio
- Drag-and-drop from Finder creates Audio cues automatically
- Self-contained workspace bundles all media into project folder
- Broken target detection (missing files flagged visually)

**Live show features:**
- Hotkey triggers (any key fires a specific cue regardless of playhead)
- MIDI control for workspace-level and per-cue triggering
- OSC control dictionary for network integration
- Companion iOS remote app

**Implications:** The "feature floor" for a credible QLab alternative is: sequential cue list with GO button, pre/post-wait timing with auto-continue/auto-follow, fade cues with configurable curves, trim/loop within files, multi-output routing, panic/stop-all, group cues, hotkey triggers, and a self-contained save format. Effects processing, spatial audio, and scripting are power-user features that can come later.

---

## Question 2: What open-source alternatives exist and where do they fall short?

**Method:** Web search (GitHub, ControlBooth forums, AlternativeTo, theater tech communities)

**Findings:**

### Serious contenders

**Linux Show Player (LiSP)** — The closest thing to an open-source QLab.
- Platform: Linux only (Python + GStreamer + PyQt, GPL-3.0)
- Features: Sequential cue list, cart layout, pre/post-wait, real-time effects (EQ, compression, pitch), MIDI/OSC, concurrent playback
- Status: Actively maintained (v0.6.5, April 2025), 284 GitHub stars
- Gap: Linux-only. Non-starter for Windows/Mac theater venues.

**SCS (Show Cue System)** — The most-recommended Windows alternative.
- Platform: Windows only, proprietary, $62–$268 depending on tier
- Features: Full cue list, multi-output routing, MIDI Show Control, OSC, DMX, video
- Status: Actively maintained (v11), strong forum reputation
- Gap: Not open source, not free, not cross-platform.

**MultiPlay** — The go-to free Windows option.
- Platform: Windows only, freeware (not open source), single developer
- Features: Cue lists, multi-output, fade, MIDI output, basic but functional
- Status: v3 in development, developer still responsive
- Gap: Windows-only, not open source, single-developer sustainability risk, primitive UX.

### Newer entrants

**LivePlay** — Cross-platform, open source, actively developed.
- Platform: Windows, Mac, Linux (Electron + Vue 3 + Howler.js, AGPL-3.0)
- Features: Hierarchical cue list, groups, cart player, audio ducking, REST API, waveform display, YouTube downloader, 20 languages
- Status: Created October 2025, 43 commits, 13 stars — very new
- Gap: No MIDI/OSC, no multi-output routing, no production track record, Electron overhead.

**QPlayer** — Windows-only, open source.
- Platform: Windows (C# / .NET 10, GPL-3.0)
- Features: Multi-format playback, concurrent cues, fade, pre-delay, preloading
- Status: v1.10.3 (October 2025), 34 stars
- Gap: Windows-only, small community.

### Abandoned projects
- **ShowQ** (Linux, C++, last commit 2015)
- **Soundclip** (Java, never released)
- **Open-Show-Cue** (browser-based, proof-of-concept, March 2026)

### Forum consensus (ControlBooth, Blue-Room, theater communities)
- Mac users: QLab (even the free stereo-only tier covers many shows)
- Windows paid: SCS (dominant recommendation)
- Windows free: MultiPlay (acknowledged as cruder)
- Linux: LiSP (the only real option)
- Cross-platform: SoundShow (€35 Pro tier, not open source)
- Fallback: "Borrow a Mac and use QLab free tier"

### The structural gap

No existing project simultaneously provides:
1. Cross-platform (Windows + Mac + Linux)
2. Open source
3. Sequential cue list with GO button
4. Reliable multi-output audio routing
5. MIDI/OSC control
6. Polished UX for non-technical operators

Linux Show Player is closest but fails on platform. LivePlay is cross-platform and open source but lacks routing, MIDI/OSC, and maturity.

**Implications:** The gap is real and well-documented. Theater communities have been asking for this for years. The closest open-source option (LiSP) proves the feature set is buildable — it just needs to be cross-platform. LivePlay proves Electron/web-audio is a viable delivery mechanism but hasn't tackled the hard audio problems (multi-output routing, low latency). A Rust/Tauri approach could potentially combine LiSP's audio seriousness with LivePlay's cross-platform reach.

---

## Question 3: Can LivePlay's architecture support the features Quercus needs?

**Method:** Codebase analysis (GitHub repo examination of source files, types, composables, build system)

**Findings:**

### What LivePlay gets right
- Clean TypeScript codebase with well-defined domain types (`BaseItem`/`AudioItem`/`GroupItem` hierarchy)
- Composable-based architecture (Vue 3 + Nuxt 3) with sensible separation of concerns
- Concurrent multi-cue playback works (Map of active cues keyed by UUID)
- Has fade-in, fade-out, and crossfade between adjacent cues
- Color coding, groups, drag-and-drop, waveform display all functional
- Solid build pipeline: electron-builder with CI/CD producing Windows/Mac/Linux binaries
- 17 releases in 5 months — active solo developer

### Critical gaps for theater cueing

**1. No sequential GO-stack model.** This is the fundamental gap. LivePlay has no concept of a "current cue pointer" that advances with each GO press. The operator must click individual play buttons or press F1 on a manually selected item. QLab's entire operator workflow is: spacebar → next cue fires → pointer advances. This would require substantial redesign of the selection model and a new "pending cue" state.

**2. No pre-wait / post-wait / auto-follow timing.** The `endBehavior` system supports "play next on end" and "loop," but there is no timed delay before a cue starts (pre-wait) or timed delay before auto-continuing (post-wait). The QLab pattern of chaining cues with precise timing offsets is not possible.

**3. No audio preloading.** Every `playCue()` creates a fresh `Howl` instance from scratch. No cues are prepared in advance. First-trigger latency is indeterminate (50-200ms on SSD, worse on HDD or network). For theater, the operator expects zero perceptible delay on GO.

**4. `setTimeout`-based custom action scheduling.** Custom actions (trigger another cue at a time point) use wall-clock `setTimeout`, not the audio clock. These timeouts are not canceled on stop/pause, not corrected for drift. A paused-then-resumed cue fires actions at wrong times.

**5. No tests.** Zero test files, no test framework configured, no CI test step. For software that operators will rely on in live productions, this is a significant reliability concern.

**6. 100ms polling for progress/fades.** Crossfade and stop-fade trigger precision is ±100ms. Fine for gradual music fades, potentially audible for tight theatrical cue timing.

### Architectural constraints that would be hard to change

- **`html5: true` on all Howler instances** — uses HTML5 Audio elements, not Web Audio API. This prevents access to `AnalyserNode` (real-time metering), `AudioContext` clock (precision scheduling), and `setSinkId()` (output routing). Switching to Web Audio mode is a deep change.
- **State management via implicit `useState` keys** — composables share state by string key convention. No central state graph. Adding complex cue-stack state would increase the implicit coupling.
- **`webSecurity: false`** — required for `file://` URL loading. Known Electron security weakness.

### What extending LivePlay would require

To add the features Quercus needs (GO stack, timing, preloading):
1. New "cue stack" concept with current-pointer and advance logic
2. Pre-wait/post-wait/auto-follow timing engine (likely needs to replace `setTimeout` with audio-clock-driven scheduling)
3. Preload system that warms Howl instances before GO
4. Test infrastructure from scratch
5. Potentially migrate from `html5: true` to Web Audio API for precision and future multi-output support

This is not "add features to LivePlay" — it's "rewrite the playback engine and operator model while keeping the UI shell."

**Implications:** LivePlay is a competent media player with a cue-list UI, not a theatrical cueing engine. The gap between "play sounds from a list" and "orchestrate timed cue sequences with a GO button" is architecturally fundamental, not incremental. Contributing these features upstream would require changes so deep that forking is more realistic than PRs — and at that point, the question becomes whether the Electron/Howler.js foundation is the right starting point vs. building on a more capable audio stack.

---

## Question 3: What audio stack should Quercus use for reliable, low-latency theater playback?

**Method:** Web search and documentation analysis (GitHub repos, crates.io, Tauri docs, audio engineering resources)

**Findings:**

### Options evaluated

Seven audio approaches were evaluated against the requirements: cross-platform, <50ms trigger-to-sound latency, 10+ simultaneous tracks, per-track volume/fade, broad format support (WAV/MP3/OGG/FLAC/AAC/AIFF), future multi-output routing extensibility.

**CPAL** (Cross-Platform Audio Library) — Low-level audio I/O. The foundation layer for all Rust audio. Abstracts WASAPI (Windows), CoreAudio (macOS), ALSA/JACK/PipeWire (Linux). Achievable latency: <5ms with ASIO/JACK, ~10ms in standard mode. Can open multiple devices simultaneously for future multi-output routing. Does not provide mixing, decoding, or higher-level features.

**rodio** — High-level playback built on CPAL. Provides `Sink` abstraction, unlimited simultaneous playback, per-sink volume, format decoding via Symphonia. Limitations: no built-in tween/fade system (must poll `set_volume()` from a timer thread), no multi-output (one device per `OutputStream`), partial lock-free design (`Arc<Mutex>` in some paths).

**kira** — Game audio library designed for precisely timed, layered audio. Lock-free command queue architecture (audio thread never blocks on application code). Built-in sample-accurate tween system for volume/pan/rate with configurable easing curves. Sub-track mixer architecture for routing groups. Clock system for beat-synchronized scheduling. Symphonia decoding. Active maintenance (v0.12.0, February 2026, 50+ releases). Gap: one AudioManager = one device (multi-output requires multiple managers).

**Symphonia** — Pure-Rust audio decoder. WAV, MP3, OGG, FLAC, AAC, AIFF, Opus, WavPack, and more. Performance within ±15% of FFmpeg. Used transitively by both rodio and kira.

**SDL2** — C library with Rust FFI bindings. No advantage over pure-Rust options, adds build complexity, unmaintained direction in Rust ecosystem.

**Web Audio API** — 30-80ms latency in Tauri's webview on Windows. No programmable multi-output routing. AudioWorklet documented as unreliable under production load. Not viable for theater.

**PortAudio / libsoundio** — Both deprecated in the Rust ecosystem. Maintainers recommend CPAL.

### Recommendation: kira + Symphonia + CPAL

kira is the clear winner for theater cueing:

1. **Lock-free audio thread** — the single most important reliability property. A slow UI frame or blocked Tauri command cannot cause an audio dropout. rodio has `Arc<Mutex>` in some paths; kira does not.

2. **Built-in tween system** — `sound_handle.set_volume(Volume::Amplitude(0.0), Tween { duration: 3s, easing: InOutCubic })` executes on the audio thread, sample-accurate. No polling loop needed. This is exactly how theater fades should work.

3. **Sub-track mixer** — sounds can route to named sub-tracks (e.g., "house mix" vs. "monitors") with independent volume and effects. This is the foundation for future multi-output routing.

4. **Symphonia decoding** — all required formats covered in pure Rust. No FFmpeg dependency.

5. **CPAL underneath** — inherits platform-specific backends including ASIO (Windows) and JACK (Linux) for pro-audio venues that need sub-5ms latency.

### Tauri integration pattern

Commands (JS → Rust): `invoke('play_cue', { cueId, volume })` → Tauri command handler → kira AudioManager. IPC latency ~0.5ms.

State (Rust → JS): Tauri v2 Channels for streaming playback position and levels at 30Hz. One aggregated message containing all active cue states, not per-cue messages.

VU meters: RMS computed on audio thread, stored in `Arc<AtomicU32>`, polled by UI update loop. No IPC traffic for metering.

### Fallback option

If kira proves too complex for phase 1, rodio + Symphonia works for basic playback with manual fade scheduling. The migration path from rodio to kira is clean — both use CPAL underneath and Symphonia for decoding. Wrapping the engine behind a `CueEngine` trait allows swapping later.

**Implications:** The technology stack for Quercus is: Tauri v2 (desktop shell) + kira/Symphonia/CPAL (Rust audio engine) + TypeScript/framework-TBD (frontend UI). Audio lives entirely in the Rust backend. The frontend sends commands and receives state updates. This architecture provides sub-10ms trigger latency, sample-accurate fades, and a clear path to multi-output routing without changing the fundamental design.

---

## Question 4: Can Quercus route audio to multiple Bluetooth speakers independently?

**Method:** Web search (Bluetooth protocols, CPAL device enumeration, OS audio routing, network audio alternatives)

**Findings:**

### The Bluetooth constraint
A2DP (the Bluetooth audio profile) is point-to-point — a single Bluetooth radio can only maintain one reliable audio stream. This is a protocol-level hardware constraint. Multiple USB Bluetooth dongles (~$10 each) solve this: each dongle pairs to one speaker and appears as a separate OS audio device that CPAL can target independently.

### Platform support for multi-dongle routing
- **Linux + PipeWire:** Well-supported. Each dongle becomes a separate sink. CPAL can open independent streams.
- **macOS:** Feasible. Each dongle becomes a separate CoreAudio device.
- **Windows:** Unreliable. Single Bluetooth stack conflicts with multiple adapters.

### Latency reality
All Bluetooth audio adds 100-300ms latency (codec + buffering) with ±100-200ms jitter. Per-device `latency_offset_ms` compensates for fixed latency but not jitter. Fine for ambient soundscapes and background music. Not suitable for cues tightly synced to stage action.

### Better alternative for site-specific theater: Snapcast
Open-source WiFi-based synchronized audio. Raspberry Pi nodes (~$15 each) act as network audio endpoints. Supports independent stream groups (different audio to different speakers). Sync within ~5ms, near-zero jitter. JSON-RPC WebSocket API controllable from Rust.

### Architectural implication (design consideration, not MVP)
Define a `SpeakerOutput` trait abstracting over transport types:
- `CpalDevice(device_name)` — local or Bluetooth audio device (covers MVP and multi-dongle setups)
- `Snapcast { host, port, client_id }` — network audio nodes for site-specific multi-speaker
- Future transports (Auracast, OSC, etc.)

Each speaker carries a `latency_offset_ms` for per-device compensation. The cue engine routes to named speakers; the transport layer handles delivery. This abstraction costs almost nothing to establish early and keeps the door open for all routing strategies.

**Implications:** Multi-speaker Bluetooth routing is achievable for latency-tolerant use cases (ambient, environmental audio) via multiple USB dongles on Linux/macOS. For tight cueing, wired interfaces or Snapcast over WiFi are the correct solutions. The key architectural decision — trait-based output abstraction with per-device latency compensation — should be present from the start even though multi-output is post-MVP.
