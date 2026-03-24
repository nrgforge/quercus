# System Design: Quercus

**Version:** 1.0
**Status:** Current
**Last amended:** 2026-03-23

## Architectural Drivers

| Driver | Type | Provenance |
|--------|------|------------|
| Sub-50ms trigger-to-sound latency | Quality Attribute | ADR-002; Essay §Audio Engine Decision |
| Lock-free audio thread (UI/IPC cannot cause dropout) | Quality Attribute | ADR-002; Invariant #7; Essay §Rust Audio Stack |
| 10+ simultaneous active cues | Quality Attribute | Essay §Non-Negotiable Core |
| Sample-accurate fades on audio thread | Quality Attribute | ADR-002; Invariant #7 |
| Deterministic Then chaining | Quality Attribute | Invariant #8; ADR-005 |
| Emergency operator UX (usable without training) | Quality Attribute | Product Discovery §Emergency Operator |
| Rust backend, TypeScript frontend | Constraint | ADR-001; ADR-002 |
| Tauri v2 as desktop shell | Constraint | ADR-001 |
| kira + Symphonia + CPAL audio stack | Constraint | ADR-002 |
| Cross-platform: Windows, macOS, Linux | Constraint | ADR-001; Essay §Problem |
| React + TypeScript frontend | Constraint | ADR-007 |
| Component-driven development (Storybook + Playwright + axe-core) | Constraint | ADR-008 |
| Show files self-contained | Constraint | ADR-004; Invariant #4 |
| Plain language vocabulary | Constraint | ADR-003 |
| Single-machine, single-output for MVP | Scale | ADR-006; Essay §Approach |
| Future multi-output via trait abstraction | Integration | ADR-006; Essay §Multi-Speaker Routing |
| Tauri IPC: commands in, channels out (30Hz) | Integration | ADR-001; ADR-002 |
| Directory bundle `.quercus/` with JSON data | Integration | ADR-004 |

**Priority:** Reliability (no dropout, panic always works) > Latency (sub-50ms GO) > Determinism (Then chains) > Usability (emergency operator) > Extensibility (multi-output future).

## Module Decomposition

### Module: Cue Model
**Purpose:** Defines all domain types for cues, cue lists, groups, sections, and their properties.
**Provenance:** Invariants #1, #6, #8, #9; ADR-003; ADR-005; Domain Model §Concepts
**Owns:** Cue, Cue List, Cue Group, Section, Cue Note, Sound (reference type), Trim, Fade (parameters), Curve, Delay (value), Then (enum), Placeholder Cue, cue identifier validation
**Depends on:** nothing
**Depended on by:** Cue Engine, Audio Playback, Show File

This is the shared vocabulary layer. Pure data types with construction and validation — no runtime behavior. Every other Rust module speaks in these types. Cue Group and Section are recursive (composable nesting). Invariant #6 (unique cue identifiers) is enforced here via validation.

### Module: Audio Playback
**Purpose:** Wraps kira to play, stop, pause, fade, and loop sounds through a speaker output.
**Provenance:** ADR-002; ADR-006; Invariant #7; Essay §Rust Audio Stack
**Owns:** Play, Stop, Pause, Resume, Fade (audio thread execution), Loop, Exit Loop, sound loading/preloading, Speaker Output trait, CpalDevice implementation, latency offset compensation
**Depends on:** Cue Model (for Sound, Trim, Fade, Curve types)
**Depended on by:** Cue Engine

This module owns the kira `AudioManager`, Symphonia decoding, and the `SpeakerOutput` trait (ADR-006). It translates domain types (Fade with a Curve over a duration) into kira API calls (tween with easing). The audio thread is kira's — this module never polls or schedules from the application thread. Invariant #7 (fades on the audio thread) is structurally guaranteed by delegating to kira's tween system.

The `SpeakerOutput` trait lives here because it defines the output contract that this module dispatches to. MVP ships `CpalDevice` targeting the system default. Future implementations (named devices, Snapcast nodes) are additive.

### Module: Cue Engine
**Purpose:** The cueing state machine — processes GO, advances the playhead, resolves Then chains, and tracks active cues.
**Provenance:** Invariants #1, #2, #5, #8, #9; ADR-005; Domain Model §Actions
**Owns:** Playhead (state), Active Cue (tracking), GO, Panic, Skip, Lock/Unlock (enforcement), Reorder, Then (chain resolution), Delay (timing execution), scoped playhead for groups
**Depends on:** Cue Model (for types), Audio Playback (to execute audio operations)
**Depended on by:** IPC Bridge

This is the heart of Quercus. The engine is **tick-driven**: the IPC Bridge calls `tick(elapsed)` at ~30Hz, and the engine polls Audio Playback handles for state and position, detects completions, fires Then chains, and advances timers. Commands (GO, Panic, Skip) are immediate; reactive behavior (Then chains, Delay timers, fade completion) resolves on tick. This split — commands are instant, reactions are polled — aligns with kira's lock-free atomic polling model (no callbacks from the audio thread).

When GO fires, the engine: reads the on-deck cue from the playhead, dispatches audio operations to Audio Playback, advances the playhead (scoped to the innermost active "in order" group per ADR-005), and evaluates Then behavior. `PlayNext` fires immediately on GO (same tick). `PlayNextWhenEnds` and `PlayNextAfter` are deferred — they resolve when `tick()` detects the completion or timer expiry. Panic delegates fade-stop-all to Audio Playback. Lock state lives here — edit commands (Reorder, property changes) are rejected when locked; playback commands (GO, Panic, Stop, Pause, Resume) always pass (invariant #5).

The engine exposes a query interface for current state: on-deck cue, all active cues with positions/levels (queried from Audio Playback), lock state, panic state. `tick()` returns a `CueEngineState` snapshot — this is what the IPC Bridge streams to the frontend at 30Hz.

### Module: Show File
**Purpose:** Persists and loads show data as a `.quercus` directory bundle, and manages the per-show sound library.
**Provenance:** Invariant #4; ADR-004; Product Discovery §Designer (Sound Library, Import)
**Owns:** Show File (serialization/deserialization), Sound Library (management), Import (file copy into bundle)
**Depends on:** Cue Model (for types to serialize)
**Depended on by:** IPC Bridge

Reads and writes `show.json` within the `.quercus/` directory. On import, copies audio files into `sounds/` or `library/` (invariant #4 — self-contained by construction). The Sound Library is a list of sounds in the bundle that aren't yet placed in any cue list — the designer's palette. Serialization uses serde with the Cue Model types.

### Module: IPC Bridge
**Purpose:** Translates Tauri commands from the frontend into Cue Engine and Show File operations, and streams state back.
**Provenance:** ADR-001; ADR-002; Scenarios §Tauri IPC Integration
**Owns:** Tauri command handlers (GO, Panic, Stop, Pause, Resume, Skip, Lock, Save, Load, Import), state streaming channel (30Hz), command-to-engine dispatch
**Depends on:** Cue Engine (for command dispatch and state queries), Show File (for save/load/import)
**Depended on by:** Frontend

This is the Tauri-specific glue. Each Tauri `#[command]` function calls the appropriate Cue Engine or Show File method. A background task polls the Cue Engine for aggregated state at 30Hz and pushes it to the frontend via a Tauri v2 Channel. The 30Hz rate is an initial target — ADR-002 flags this as needing spike validation, particularly on Windows.

### Module: Frontend
**Purpose:** The operator and designer UI — Live View, Edit View, GO button, cue list, and all visual interaction.
**Provenance:** Product Discovery §Operator, §Designer, §Emergency Operator; ADR-001; ADR-003; ADR-007; ADR-008
**Owns:** Live View, Edit View, Lock (UI toggle), GO button, cue list display, drag-and-drop (dnd-kit), cue note display, active cue dashboard, sound library panel, Storybook stories, Playwright screenshot baselines, axe-core accessibility checks
**Depends on:** IPC Bridge (via Tauri invoke/channel)
**Depended on by:** nothing

React + TypeScript in Tauri's webview (ADR-007). The frontend is a display layer, not a logic layer (ADR-002). It sends commands and renders state. Plain language vocabulary (ADR-003) governs all labels.

All stakeholder-facing components are developed in Storybook with stories covering their meaningful visual states (ADR-008). Playwright captures screenshot baselines of approved stories for automated regression detection. axe-core enforces WCAG 2.1 AA as an accessibility floor. Cognitive simplicity for the emergency operator (visual prominence of GO, cue note clarity) requires human review in Storybook — axe-core does not substitute for this.

30Hz state updates from the Tauri Channel require attention to React rendering performance. `React.memo` and `useMemo` are the expected mitigation; if insufficient, SolidJS is the named fallback (ADR-007). Storybook stories verify static component states — the 30Hz streaming scenario requires a separate integration test during the IPC spike (ADR-002 risk).

## Responsibility Matrix

| Domain Concept/Action | Owning Module | Provenance |
|----------------------|---------------|------------|
| Cue (type) | Cue Model | Invariant #1, #6, #9 |
| Cue List (type) | Cue Model | Invariant #1, #6 |
| Cue Group (type) | Cue Model | ADR-005 |
| Section (type) | Cue Model | Domain Model §Concepts |
| Cue Note (type) | Cue Model | Product Discovery §Operator |
| Sound (reference type) | Cue Model | ADR-002 |
| Trim (type) | Cue Model | Domain Model §Concepts |
| Fade (parameters type) | Cue Model | Invariant #7 |
| Curve (type) | Cue Model | Domain Model §Concepts |
| Delay (value type) | Cue Model | Domain Model §Concepts |
| Then (enum type) | Cue Model | Invariant #8; ADR-005 |
| Placeholder Cue (type) | Cue Model | Invariant #9 |
| Cue identifier validation | Cue Model | Invariant #6 |
| Playhead (state) | Cue Engine | Invariant #1; ADR-005 |
| Active Cue (tracking) | Cue Engine | Invariant #2; ADR-005 |
| GO (orchestration) | Cue Engine | Invariant #1 |
| Panic (orchestration) | Cue Engine | Invariant #2 |
| Skip | Cue Engine | Domain Model §Actions |
| Lock/Unlock (enforcement) | Cue Engine | Invariant #5 |
| Reorder | Cue Engine | Domain Model §Actions |
| Then (chain resolution) | Cue Engine | Invariant #8; ADR-005 |
| Delay (timing execution) | Cue Engine | Domain Model §Actions |
| Scoped playhead (groups) | Cue Engine | ADR-005; Invariant #1 amendment |
| Play (audio) | Audio Playback | ADR-002 |
| Stop (audio) | Audio Playback | ADR-002 |
| Pause (audio) | Audio Playback | ADR-002 |
| Resume (audio) | Audio Playback | ADR-002 |
| Fade (audio thread execution) | Audio Playback | Invariant #7; ADR-002 |
| Loop (audio) | Audio Playback | ADR-002 |
| Exit Loop (audio) | Audio Playback | Domain Model §Actions |
| Sound loading/preloading | Audio Playback | ADR-002; Essay §Rust Audio Stack |
| Speaker Output trait | Audio Playback | ADR-006 |
| CpalDevice implementation | Audio Playback | ADR-006 |
| Latency offset compensation | Audio Playback | ADR-006 |
| Show File (persistence) | Show File | Invariant #4; ADR-004 |
| Sound Library (management) | Show File | Product Discovery §Designer |
| Import (file copy) | Show File | Invariant #4; ADR-004 |
| Tauri command handlers | IPC Bridge | ADR-001; ADR-002 |
| State streaming (30Hz) | IPC Bridge | ADR-002; Scenarios §IPC Integration |
| Live View | Frontend | Product Discovery §Operator |
| Edit View | Frontend | Product Discovery §Designer |
| Lock (UI toggle) | Frontend | Invariant #5 |
| GO button | Frontend | Product Discovery §Emergency Operator |
| Drag-and-drop | Frontend | Product Discovery §Designer |
| Cue note display | Frontend | Product Discovery §Operator |
| Storybook stories (component states) | Frontend | ADR-008 |
| Playwright screenshot baselines | Frontend | ADR-008 |
| axe-core accessibility checks | Frontend | ADR-008 |

## Dependency Graph

```
Frontend → IPC Bridge → Cue Engine → Audio Playback
                     ↘               ↗
                      Show File → Cue Model ←──────┘
```

**Directed edges:**
- Frontend → IPC Bridge
- IPC Bridge → Cue Engine
- IPC Bridge → Show File
- Cue Engine → Cue Model
- Cue Engine → Audio Playback
- Audio Playback → Cue Model
- Show File → Cue Model

**No cycles.**

**Layering rules:**
- **Inner (no Quercus dependencies):** Cue Model
- **Middle (depends on inner only):** Audio Playback, Show File
- **Outer (depends on inner + middle):** Cue Engine
- **Shell (depends on outer + middle):** IPC Bridge
- **External (depends on shell only):** Frontend

**Direction rule:** Inner modules never import outer modules. Cue Model never imports anything. Audio Playback and Show File never import Cue Engine or IPC Bridge. Cue Engine never imports IPC Bridge.

**Fan-out note:** Cue Model is depended on by everything — this is correct and intentional. It is a pure type library with no behavior, so wide fan-in does not create coupling risk.

## Integration Contracts

### Cue Engine → Cue Model
**Protocol:** Direct Rust imports — Cue Engine uses Cue Model types as its primary data structures.
**Shared types:** `Cue`, `CueList`, `CueGroup`, `Then`, `Delay`, `Section`, `PlaceholderCue`, `CueId`
**Error handling:** Cue Model validation returns `Result` types. Cue Engine propagates validation errors to callers.
**Owned by:** Cue Model defines all types; Cue Engine consumes them.

### Cue Engine → Audio Playback
**Protocol:** Method calls on an `AudioPlayback` trait. Two categories:
- **Commands** (called by engine in response to operator actions): `play(cue) → PlaybackHandle`, `fade_out(handle, duration)`, `stop(handle)`
- **Queries** (called by engine on tick to poll audio state): `state(handle) → PlaybackState`, `position(handle) → f64` (seconds)

Commands are fire-and-forget. Queries are lock-free reads (kira uses atomics — no contention with the audio thread). The engine polls queries at ~30Hz via `tick()` to detect completions (for Then chains) and report positions (for UI).

**Shared types:** `PlaybackHandle` (opaque u64), `PlaybackState` (Playing, Pausing, Paused, Stopping, Stopped). Cue Model types (`Sound`, `Trim`, `Fade`, `Curve`) cross this boundary for play configuration.
**Error handling:** Audio failures (file not found, decode error, device lost) return errors. Cue Engine logs and continues — a single failed cue must not halt the cueing state machine.
**Owned by:** Cue Engine defines the `AudioPlayback` trait; Audio Playback implements it wrapping kira.

### Audio Playback → Cue Model
**Protocol:** Direct Rust imports — Audio Playback reads Sound, Trim, Fade, Curve types to configure kira playback.
**Shared types:** `Sound`, `Trim`, `Fade`, `Curve`
**Error handling:** N/A — pure type consumption.
**Owned by:** Cue Model defines all types.

### Show File → Cue Model
**Protocol:** Serde serialization/deserialization of Cue Model types to/from JSON.
**Shared types:** All Cue Model types (must derive `Serialize`/`Deserialize`).
**Error handling:** Deserialization errors (corrupt file, schema mismatch) return structured errors with context. Forward-compatible: unknown fields are ignored (serde `deny_unknown_fields` is NOT used).
**Owned by:** Cue Model defines types and serde attributes; Show File owns the file I/O.

### IPC Bridge → Cue Engine
**Protocol:** Tauri `#[command]` functions call Cue Engine methods. State queries return serializable snapshots.
**Shared types:** Cue Engine exposes a `CueEngineState` struct (on-deck cue, active cues with positions/levels, lock state) serializable to JSON for the Channel.
**Error handling:** Engine errors are mapped to Tauri `InvokeError` responses. The frontend displays them.
**Owned by:** Cue Engine defines its public API; IPC Bridge wraps it in Tauri commands.

### IPC Bridge → Show File
**Protocol:** Tauri `#[command]` functions call Show File methods for save, load, and import.
**Shared types:** File paths (as strings). On load, Show File returns a `CueList` that the IPC Bridge passes to Cue Engine.
**Error handling:** File I/O errors mapped to Tauri `InvokeError`.
**Owned by:** Show File defines its public API; IPC Bridge wraps it.

### Frontend → IPC Bridge
**Protocol:** Tauri `invoke()` for commands, Tauri Channel listener for state streaming. JSON serialization.
**Shared types:** TypeScript interfaces mirroring the Rust command/state types. These are the only types that must be kept in sync across the language boundary.
**Error handling:** Frontend displays errors from invoke rejections. Channel disconnects trigger a reconnection attempt or error state.
**Owned by:** IPC Bridge defines the command/channel contract; Frontend consumes it.

## Fitness Criteria

| Criterion | Measure | Threshold | Derived From |
|-----------|---------|-----------|-------------|
| Module responsibility balance | Glossary entries per module | No module owns more than 15 entries | Responsibility Matrix |
| Dependency direction | Import analysis | Inner modules have zero imports from outer modules | Layering rules |
| Audio isolation | kira/CPAL/Symphonia imports | Appear only in Audio Playback module | ADR-002; ADR-006 |
| Tauri isolation | Tauri imports | Appear only in IPC Bridge module | ADR-001 |
| Engine testability | Cue Engine test dependencies | Cue Engine tests run without audio hardware (mock Audio Playback) | Invariants #1, #2, #8 |
| Cue Model purity | Side effects in Cue Model | Zero I/O, zero state mutation, zero external calls | Layering rules |
| Lock invariant | Lock behavior coverage | Tests verify all playback actions pass when locked | Invariant #5 |
| Panic invariant | Panic coverage | Tests verify panic in every application state | Invariant #2 |
| Self-containment | Show file portability | Import test verifies no external path references | Invariant #4 |
| Swap cost | Audio backend swap | Replacing Audio Playback internals touches ≤2 modules | ADR-002 (rodio fallback) |
| Story coverage | Storybook stories for stakeholder-facing components | Every component serving the 3 UX bars (emergency operator, operator, designer) has stories for all meaningful states | ADR-008 |
| Accessibility floor | axe-core results | Zero WCAG 2.1 AA violations on all stakeholder-facing stories | ADR-008 |
| Screenshot baselines | Playwright screenshot tests | All approved stories have screenshot baselines; CI fails on unintended visual changes | ADR-008 |
| React isolation | React/Storybook/Playwright imports | Appear only in Frontend module | ADR-007; ADR-008 |

## Test Architecture

### Boundary Integration Tests

| Dependency Edge | Integration Test | What It Verifies |
|----------------|-----------------|------------------|
| Cue Engine → Cue Model | `engine_reads_cue_properties` | Engine correctly interprets Then, Delay, Group mode from real Cue types |
| Cue Engine → Audio Playback | `go_triggers_audio_play` | GO dispatches play with correct Sound, Trim, volume to real Audio Playback (or a real-typed test double) |
| Audio Playback → Cue Model | `playback_accepts_domain_types` | Audio Playback correctly reads Sound path, Trim region, Fade parameters, Curve shape from real Cue Model types |
| Audio Playback → Speaker Output | `playback_routes_through_trait` | Audio routes through SpeakerOutput trait to CpalDevice (integration test with real audio device, or a test output implementation) |
| Show File → Cue Model | `roundtrip_serialization` | Serialize a CueList with all property variants to JSON and deserialize back — result equals original |
| IPC Bridge → Cue Engine | `tauri_go_dispatches_to_engine` | Tauri GO command reaches engine and fires the on-deck cue |
| IPC Bridge → Show File | `tauri_save_load_roundtrip` | Save via Tauri command, load via Tauri command, cue list matches |
| Frontend → IPC Bridge | `go_button_dispatches_command` | Clicking GO in React triggers Tauri invoke, engine receives command |
| Frontend (Storybook) | `component_states_render` | Each stakeholder-facing component renders all story states without error |
| Frontend (Playwright) | `screenshot_baselines_match` | Approved story screenshots match current render |
| Frontend (axe-core) | `accessibility_zero_violations` | All stakeholder-facing stories pass WCAG 2.1 AA |

### Invariant Enforcement Tests

| Invariant | Enforcement Location | Test |
|-----------|---------------------|------|
| #1 GO unconditional (+ scoped playhead) | Cue Engine | `go_always_fires`: GO works when locked, in edit view, at start, mid-show. `go_scoped_to_group`: GO advances within active in-order group. |
| #2 Panic unconditional | Cue Engine | `panic_always_stops`: Panic works regardless of lock, view, modal state. `double_panic_hard_stops`: Second panic during fade = immediate silence. |
| #3 Playback view-independent | Acceptance | `same_behavior_both_views`: Fire same cue in edit and live view, verify identical audio output. |
| #4 Self-contained show files | Show File | `import_copies_file`: Imported sound exists in bundle. `load_on_fresh_path`: Load show from different directory, all sounds resolve. |
| #5 Lock prevents edits, not playback | Cue Engine | `lock_blocks_reorder`: Reorder rejected when locked. `lock_allows_go_panic_stop`: All playback commands pass when locked. |
| #6 Unique cue identifiers | Cue Model | `reject_duplicate_id`: Adding a cue with a duplicate ID within the same list returns an error. |
| #7 Fades on audio thread | Audio Playback | `fade_uses_kira_tween`: Fade dispatches to kira's tween system (not an app-side polling loop). |
| #8 Deterministic Then chains | Cue Engine | `then_chain_deterministic`: Same cue list + same trigger sequence = same result, verified over multiple runs. |
| #9 Placeholder holds position | Cue Engine | `placeholder_fires_silently`: Placeholder with no sound completes immediately. `placeholder_in_then_chain`: Then chain continues through placeholder without break. |

### Test Layers

- **Unit tests:** Verify logic within a single module. Cue Model: type construction, validation, identifier uniqueness. Cue Engine: playhead advancement, Then resolution, group scoping, lock enforcement — may mock Audio Playback. Audio Playback: kira command construction from domain types. Show File: serialization/deserialization, path handling.
- **Integration tests:** Verify real data flow across module boundaries. Every edge in the dependency graph has at least one integration test using real types on both sides. Audio Playback integration tests require an audio device (or a test `SpeakerOutput` implementation that captures output without playing).
- **Acceptance tests:** Verify scenarios end-to-end with full wiring. Cue Engine + Audio Playback + real Cue Model types. Show File roundtrip with real file I/O. IPC Bridge tests with Tauri test harness where available.
- **Visual regression tests (Frontend):** Playwright screenshot comparisons against Storybook story baselines. Baselines established on macOS; CI runs against macOS baselines. Cross-platform visual correctness verified via manual spot-checks on Windows/Linux.
- **Accessibility tests (Frontend):** axe-core runs against all stakeholder-facing Storybook stories. Zero WCAG 2.1 AA violations required. Does not substitute for human review of cognitive simplicity (emergency operator UX bar).

## Roadmap

See [`./docs/roadmap.md`](./docs/roadmap.md) for the current roadmap — work packages, classified dependencies, transition states, and open decision points.

## Design Amendment Log

| # | Date | What Changed | Trigger | Provenance | Status |
|---|------|-------------|---------|------------|--------|
| 1 | 2026-03-23 | Added React + TypeScript constraint, Storybook/Playwright/axe-core constraint to Architectural Drivers; Frontend module updated to specify React | ADR-007, ADR-008 | Product Discovery §Emergency Operator; ADR-001 deferred choice | Applied |
| 2 | 2026-03-23 | Cue Engine is now tick-driven (~30Hz). AudioPlayback trait expanded with `state(handle)` and `position(handle)` queries. Then chains resolve reactively on tick, not synchronously on GO. Integration contract updated. | Build: Then scenario group requires completion detection; kira spike confirmed polling model | Invariant #8 (deterministic chains); ADR-002 (kira) | Applied |
