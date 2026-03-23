# ADR-002: Rust Audio Backend with kira, Symphonia, and CPAL

**Status:** Accepted

## Context

The research evaluated seven audio approaches: CPAL, rodio, kira, Symphonia, SDL2, Web Audio API, and PortAudio/libsoundio. The core requirements are: sub-50ms trigger-to-sound latency, 10+ simultaneous active cues, per-cue volume and sample-accurate fades (invariant #7), broad format support (WAV, MP3, OGG, FLAC, AAC, AIFF), and a future path to multi-output speaker routing.

Web Audio API in Tauri's webview was measured at 30-80ms latency on Windows — above the perceptual threshold for tight cue timing. rodio lacks a built-in tween system and has partial lock-free guarantees. kira provides a lock-free command queue (audio thread never blocks on application code), a built-in tween system with configurable easing curves, and a sub-track mixer for logical routing groups.

Invariant #7 (fades execute on the audio thread) and invariant #8 (Then behaviors chain deterministically) require an audio engine where timing is controlled by the audio thread, not the UI thread.

## Decision

Audio lives entirely in the Rust backend:
- **kira** as the playback engine — lock-free command queue, sample-accurate tweens, sub-track mixer
- **Symphonia** (via kira's `symphonia-all` feature) as the format decoder — pure Rust, no C dependencies
- **CPAL** (via `kira-cpal`) as the audio I/O layer — WASAPI on Windows, CoreAudio on macOS, ALSA/JACK/PipeWire on Linux

The frontend sends commands (GO, Panic, Fade, Stop) via Tauri IPC. Playback state (positions, levels, active cue status) streams back to the frontend via Tauri v2 Channels at 30Hz as a single aggregated message.

rodio remains a fallback option if kira's API proves overly complex for the MVP. Both use CPAL and Symphonia underneath, so migration is feasible behind a trait boundary.

## Consequences

**Positive:**
- Lock-free audio thread — a slow UI frame or blocked IPC call cannot cause an audio dropout (critical for live performance)
- Sample-accurate fades via kira's tween system satisfy invariant #7 without application-side polling
- Pure Rust stack — no FFmpeg, no C library dependencies, simplified cross-compilation
- CPAL's device enumeration supports future multi-output routing (multiple `AudioManager` instances bound to different devices)

**Negative:**
- kira is a game audio library — its API terminology and patterns may not map 1:1 to theater cueing concepts. A Quercus-specific abstraction layer will be needed.
- kira's sub-track mixer routes within a single audio device. True multi-device routing requires multiple `AudioManager` instances — workable but not first-class in kira's API.

**Risk:**
- The 30Hz state streaming assumption (Tauri v2 Channels sustaining aggregated updates without perceptible lag) is unvalidated. A spike should verify this during the first audio-UI integration, particularly on Windows where IPC latency is reportedly higher.

**Neutral:**
- All audio state (active cues, playhead, timing engine) lives in the Rust process. The frontend is a display layer, not a logic layer.
