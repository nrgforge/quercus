# Roadmap: Quercus

**Generated:** 2026-03-23
**Derived from:** System Design v1.0 (amended); ADR-001 through ADR-008

## Work Packages

### WP-A: Cue Model — Domain Types

**Objective:** Establish the shared type vocabulary that every other module depends on.

**Changes:**
- Define all domain types: `Cue`, `CueList`, `CueGroup`, `Section`, `CueNote`, `Sound`, `Trim`, `Fade`, `Curve`, `Delay`, `Then`, `PlaceholderCue`, `CueId`
- Implement cue identifier uniqueness validation (invariant #6)
- Derive `Serialize`/`Deserialize` for all types (needed by Show File)
- Recursive nesting for `CueGroup` and `Section`

**Scenarios covered:** Supports all scenarios (type foundation). Directly testable: GO on placeholder (invariant #9 type), unique IDs (invariant #6).

**Dependencies:** None — this is the foundation.

---

### WP-B: Audio Playback — kira Integration

**Objective:** Play, stop, fade, loop, and preload sounds through a kira-backed engine with a trait-based output abstraction.

**Changes:**
- Wrap kira `AudioManager` with domain-typed interface: `play(Sound, Trim, volume)`, `stop(handle)`, `fade(handle, Fade)`, `pause/resume(handle)`, `loop/exit_loop(handle)`
- Define `SpeakerOutput` trait with `CpalDevice` implementation (ADR-006)
- Sound preloading on import/load
- `PlaybackHandle` type for active sound tracking
- Query interface for playback position and levels

**Scenarios covered:** Fade smoothly transitions volume, Fade executes on audio thread, Trim sets start/end, Loop repeats trimmed region, Exit Loop finishes current iteration.

**Dependencies:** WP-A (hard — needs Sound, Trim, Fade, Curve types)

---

### WP-C: Cue Engine — State Machine

**Objective:** Implement the cueing state machine: GO, Panic, playhead, Then chains, group scoping, lock enforcement.

**Changes:**
- Playhead tracking with advancement logic
- GO: fire on-deck cue via Audio Playback, advance playhead
- Panic: first press fade-all, second press hard-stop (invariant #2)
- Skip: advance without firing
- Then chain resolution: wait-for-GO, play-next, play-next-when-ends, play-next-after-duration (invariant #8)
- Delay timing execution
- Scoped playhead for in-order groups (ADR-005)
- All-at-once group fire, playlist auto-advance
- Group completion tracking (all children done, recursive)
- Active cue registry with state queries
- Lock enforcement: reject edits, pass playback (invariant #5)

**Scenarios covered:** GO and Playhead Advancement (6), Panic (4), Then Behavior (6), Delay (2), Cue Groups (7), Lock (2) — 27 of 44 scenarios.

**Dependencies:** WP-A (hard — cue types), WP-B (hard — audio operations)

---

### WP-D: Show File — Persistence and Sound Library

**Objective:** Save, load, and manage `.quercus` show file bundles with per-show sound library.

**Changes:**
- Serialize `CueList` + metadata to `show.json` (serde_json)
- Deserialize with forward compatibility (ignore unknown fields)
- Import: copy audio file into `sounds/` or `library/` directory (invariant #4)
- Sound Library management: list, add, remove from library
- Create new show file (directory + structure)

**Scenarios covered:** Show File (3), Import and Sound Library (2) — 5 scenarios.

**Dependencies:** WP-A (hard — cue types for serialization)

---

### WP-E: IPC Bridge — Tauri Commands and Channels

**Objective:** Wire the Cue Engine and Show File to the frontend via Tauri's IPC mechanisms.

**Changes:**
- Tauri `#[command]` functions for: GO, Panic, Stop, Pause, Resume, Skip, Lock, Reorder, Save, Load, Import
- State streaming: 30Hz aggregated state via Tauri v2 Channel
- `CueEngineState` serializable snapshot type
- Error mapping to Tauri `InvokeError`

**Scenarios covered:** Tauri IPC Integration (2) — GO command flow, state streaming.

**Dependencies:** WP-C (hard — engine to dispatch to), WP-D (implied — save/load through IPC, but could stub initially)

---

### WP-F: Frontend — React UI with Storybook-Driven Development

**Objective:** Build the operator and designer UI using React + TypeScript, developed component-by-component in Storybook with Playwright screenshot baselines and axe-core accessibility checks.

**Changes:**
- Initialize React + TypeScript in Tauri webview (ADR-007)
- Set up Storybook with axe-core addon and Playwright screenshot integration (ADR-008)
- Component library (developed in Storybook, each with stories for meaningful states):
  - `GoButton` — visually dominant, emergency operator UX bar
  - `CueRow` — states: on-deck, playing, paused, placeholder, locked
  - `CueList` — ordered list with drag-and-drop reorder (dnd-kit)
  - `CueNoteDisplay` — prominently visible for on-deck cue
  - `ActiveCueDashboard` — real-time position/level for all active cues (30Hz)
  - `SoundLibraryPanel` — drag-to-cue-list
- Live View: compose components for operator workflow
- Edit View: compose components for designer workflow with property editing, timing configuration
- Lock toggle (disables edit controls visually, invariant #5)
- Import via drag-and-drop from OS file manager
- State consumption from Tauri Channel (30Hz updates, `React.memo`/`useMemo` for performance)
- Playwright screenshot baselines for all approved stories (macOS primary)
- axe-core zero-violation target on all stakeholder-facing stories

**Scenarios covered:** Component-Driven Frontend (7), Lock (2), Import/Sound Library (2), GO (via UI button), Tauri IPC Integration (2 — frontend side) — 13 scenarios directly, all others have UI implications.

**Dependencies:** WP-E (hard — needs IPC bridge for all communication)

---

## Dependency Graph

```
WP-F ──→ WP-E ──→ WP-C ──→ WP-B ──→ WP-A
                ↘         ↗
                 WP-D ──→
```

**Classification key:**
- **Hard dependency (solid lines above):** Cannot build B without A — structural necessity. Code imports/extends/requires A's output.
- **Implied logic:** Simpler to build A first, but not structurally required.
- **Open choice:** Genuinely independent — build in any order.

| From | To | Classification | Reason |
|------|----|---------------|--------|
| WP-B → WP-A | Hard | Audio Playback imports Cue Model types |
| WP-C → WP-A | Hard | Cue Engine imports Cue Model types |
| WP-C → WP-B | Hard | Cue Engine calls Audio Playback to execute audio |
| WP-D → WP-A | Hard | Show File serializes Cue Model types |
| WP-E → WP-C | Hard | IPC Bridge dispatches to Cue Engine |
| WP-E → WP-D | Implied | IPC Bridge calls Show File, but could stub save/load initially |
| WP-F → WP-E | Hard | Frontend communicates only through IPC Bridge |
| WP-B ↔ WP-D | Open choice | No dependency between Audio Playback and Show File |

## Transition States

### TS-1: Headless Audio (after WP-A + WP-B)

The system can load and play sounds programmatically from Rust tests and examples. No cueing logic yet — just `play("thunder.wav", trim, volume)`. Validates the kira integration, format support, latency, and the SpeakerOutput trait. This is the natural point for the 30Hz state-streaming spike (ADR-002 risk).

### TS-2: Headless Cueing Engine (after WP-A + WP-B + WP-C)

A complete cueing engine callable from Rust. A test harness or CLI can: load a cue list, press GO, hear sounds, observe Then chains, panic. All 27 engine scenarios are verifiable. No UI, no persistence — cue lists are constructed in code. This proves the core domain logic before any UI or IPC complexity.

### TS-3: Persistent Headless Engine (after WP-A + WP-B + WP-C + WP-D)

The engine can load a `.quercus` show file from disk and run it. A show can be authored as JSON (or by a simple CLI tool), saved, transferred to another machine, and played back. The full Rust backend works end-to-end without a frontend.

### TS-4: Full Application (after all WPs)

The complete Tauri desktop application. React frontend renders Live View and Edit View, communicates with the Rust backend via IPC. All 44 scenarios are verifiable through the UI. Storybook provides a component catalog with screenshot baselines and accessibility checks. The emergency operator can walk up to Live View and operate the show from the GO button and cue notes alone.

## Open Decision Points

- **30Hz state streaming + React rendering validation:** ADR-002 flags the Tauri v2 Channel at 30Hz as an unvalidated assumption, particularly on Windows. ADR-007 adds a second unvalidated assumption: React's virtual DOM rendering at 30Hz with memoization. The spike during or after WP-B (at TS-1) should validate both the IPC throughput and a React rendering test with 10+ active cue state objects. If React memoization proves insufficient, SolidJS is the named fallback (ADR-007).

- **Cue Engine timer implementation:** Delay and "Then: play next after [duration]" require timing. Options: kira's clock system, `tokio` timers, or `std::thread::sleep` in a dedicated thread. The choice depends on whether timing needs sample-accuracy (kira clock) or millisecond-accuracy (tokio/std) is sufficient.

- **Test audio output strategy:** Integration tests for Audio Playback need a `SpeakerOutput` implementation that doesn't produce audible output. Options: a null/capture implementation of the trait, or kira's mock backend if available.

## Completed Work Log

*No completed cycles yet.*
