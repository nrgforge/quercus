# Field Guide: Quercus

**Generated:** 2026-03-23
**Derived from:** System Design v1.0 (amended), current implementation

## How to Use This Guide

This guide maps the system design's modules to their current implementation state. It is a reference — consult the entry for the module you're working in or exploring. For the overall architecture, read the system design. For routing to the right document, read ORIENTATION.md.

---

## Module: Cue Model

**Implementation state:** Complete (for WP-A scope)
**Code location:** `crates/quercus-model/src/lib.rs` (245 lines)
**Stability:** Settled

### Domain Concepts in Code

| Concept | Code Manifestation | Location |
|---------|-------------------|----------|
| Cue | `pub struct Cue` | `quercus-model/src/lib.rs:88` |
| Cue List | `pub struct CueList` | `quercus-model/src/lib.rs:191` |
| Cue Identifier | `pub struct CueId(String)` | `quercus-model/src/lib.rs:5` |
| Then | `pub enum Then { WaitForGo, PlayNext, PlayNextWhenEnds, PlayNextAfter(f64) }` | `quercus-model/src/lib.rs:19` |
| Cue Action | `pub enum CueAction { PlaySound, Placeholder, Fade{..}, Group{..} }` | `quercus-model/src/lib.rs:47` |
| Curve | `pub enum Curve { Linear }` | `quercus-model/src/lib.rs:32` |
| Cue Group (type) | `CueAction::Group { mode: GroupMode, children: Vec<Cue> }` | `quercus-model/src/lib.rs:60` |
| Group Mode | `pub enum GroupMode { InOrder, AllAtOnce }` | `quercus-model/src/lib.rs:38` |
| Trim | `pub struct Trim { start: f64, end: f64 }` | `quercus-model/src/lib.rs:68` |
| Loop Count | `pub enum LoopCount { Once, Times(u32), Infinite }` | `quercus-model/src/lib.rs:77` |
| Delay (value) | `pub delay: f64` field on `Cue` | `quercus-model/src/lib.rs:94` |
| Placeholder Cue | `Cue::placeholder()` constructor + `CueAction::Placeholder` | `quercus-model/src/lib.rs:114` |
| Fade (parameters) | `CueAction::Fade { target, target_volume, duration, curve }` | `quercus-model/src/lib.rs:53` |

### Design Rationale

This module exists to be the shared vocabulary layer — pure data types with no runtime behavior. Every other Rust module speaks in these types. Provenance: Invariants #1, #6, #8, #9; ADR-003; ADR-005.

Key design choices:
- **`CueAction` enum** rather than boolean flags — models what a cue does when fired. Extensible for future action types.
- **Groups are recursive** via `CueAction::Group { children: Vec<Cue> }` — nesting composes naturally.
- **Builder pattern** for optional properties — `Cue::new().with_trim().with_loop().with_delay()` keeps constructors clean.
- All types derive `Serialize`/`Deserialize` (needed by Show File) and `PartialEq` (needed by Group's `Vec<Cue>`).

### Not Yet Implemented

- `Section` type (design document lists it, not needed for WP-A scenarios)
- `CueNote` type
- `Sound` reference type (currently implicit — cues reference sounds by convention, not by a typed path)
- Cue identifier uniqueness validation (invariant #6 — enforcement not yet built)

### Key Integration Points

- **Cue Engine** — consumes all types. Engine owns the runtime semantics; model owns the shapes.
- **Show File** (future) — will serialize/deserialize these types via serde.

---

## Module: Cue Engine

**Implementation state:** Complete (for WP-A scope)
**Code location:** `crates/quercus-engine/src/` (3 files, 528 lines total)
**Stability:** Settled for current scenarios; will grow with Stop/Pause/Resume, state snapshots

### File Structure

| File | Purpose | Lines |
|------|---------|-------|
| `lib.rs` | Crate root — re-exports only | 5 |
| `playback.rs` | `AudioPlayback` trait, `PlaybackHandle`, `PlaybackState` | 28 |
| `engine.rs` | `CueEngine` struct, `PanicState`, all internal types and methods | 495 |

The split separates the **stable contract** (playback trait — changes when the audio boundary changes) from the **growing implementation** (engine — absorbs every new scenario). Tests import from the crate root and are unaffected by internal file organization.

### Domain Concepts in Code

| Concept | Code Manifestation | Location |
|---------|-------------------|----------|
| Playhead (state) | `playhead: usize` field + scope-aware helpers | `engine.rs:68, 207-232` |
| Active Cue (tracking) | `struct ActiveCue { id, handle }` + `active_cues: Vec<ActiveCue>` | `engine.rs:15, 72` |
| GO (orchestration) | `pub fn go(&mut self)` → `fire_at_playhead()` | `engine.rs:115` |
| Panic (orchestration) | `pub fn panic(&mut self)` — two-state machine (Normal/Fading) | `engine.rs:412-446` |
| Skip | `pub fn skip(&mut self)` | `engine.rs:455` |
| Lock/Unlock | `pub fn lock/unlock/is_locked` + guard in `remove_cue` | `engine.rs:463-487` |
| Then (chain resolution) | `PendingThen` enum + evaluation in `fire_cue()` + resolution in `tick()` | `engine.rs:22-29, 360-394, 135-168` |
| Delay (timing execution) | `PendingDelay` struct + resolution in `tick()` | `engine.rs:32-36, 121-138` |
| Scoped playhead (groups) | `GroupScope` struct + `group_stack: Vec<GroupScope>` | `engine.rs:53-56, 79` |
| Exit Loop | `pub fn exit_loop(&mut self, cue_id)` — routes to playback handle | `engine.rs:449` |
| Audio Playback (trait) | `pub trait AudioPlayback` — commands + queries | `playback.rs:18` |
| Playback Handle | `pub struct PlaybackHandle(pub u64)` — opaque handle | `playback.rs:4` |

### Design Rationale

The engine is **tick-driven**: commands (GO, Panic, Skip) execute immediately; reactive behavior (Then chains, Delay timers, group completions) resolves when `tick(elapsed)` polls audio state. This aligns with kira's lock-free atomic polling model — no callbacks from the audio thread.

Key structural choices:
- **Scope stack for groups** — `group_stack: Vec<GroupScope>` gives the playhead hierarchical context. In-order groups push a scope; GO operates within the innermost scope. All-at-once groups fire children recursively without pushing a scope.
- **`PendingGroupCompletion`** — tracks child handles for all-at-once groups whose Then depends on all children finishing. Resolved in `tick()` by polling handle states.
- **`fire_cue()` is the core dispatch** (72 lines) — matches on `CueAction`, executes the action, then evaluates `Then`. Growth risk: new action types extend this function.
- **Clone-before-mutate** — cues are cloned out of the cue list / group scope before `fire_cue` to avoid borrow conflicts with `&mut self`. Acceptable cost for the data sizes involved.

### Growth Pattern

When `engine.rs` passes ~600 lines, the next decomposition candidates are:
1. **Extract tick resolution** — the three phases of `tick()` (drain, resolve thens, resolve groups) into a `tick.rs` or methods on a resolver type.
2. **Extract group logic** — scope management and group completion tracking are cohesive and could form a `groups.rs`.

For now, these are too tightly coupled to the engine state to justify separate files.

### Key Integration Points

- **Cue Model** — imports all domain types. Engine gives them runtime semantics.
- **Audio Playback** (trait) — engine calls commands (`play`, `fade`, `stop`, `exit_loop`) and polls queries (`state`, `position`) through this trait. In tests, `RecordingPlayback` (test double) implements it. In production, a kira wrapper will.
- **IPC Bridge** (future) — will call engine methods and stream `tick()` state snapshots to the frontend.

---

## Module: Audio Playback

**Implementation state:** Planned (trait defined, no kira implementation yet)
**Code location:** Trait in `crates/quercus-engine/src/playback.rs`; real implementation will be a separate crate
**Stability:** In flux — trait is settled, implementation is WP-B

### Design Rationale

The `AudioPlayback` trait lives in the engine crate because the engine defines the contract it needs. The real implementation (kira wrapper) will live in a `quercus-audio` crate (or similar) that depends on both `quercus-model` (for `Cue`, `Curve` types) and `quercus-engine` (for the `AudioPlayback` trait).

The trait's command/query split mirrors kira's architecture: commands are fire-and-forget, queries are lock-free atomic reads. `state(handle) → PlaybackState` and `position(handle) → f64` are polled at ~30Hz by `tick()`.

### Key Integration Points

- **Cue Engine** — the only consumer of this trait
- **Cue Model** — `play()` receives a `&Cue` (carrying trim, loop, etc.); `fade()` receives a `Curve`

---

## Module: Show File

**Implementation state:** Planned
**Code location:** Not yet created
**Stability:** In flux

---

## Module: IPC Bridge

**Implementation state:** Planned
**Code location:** Not yet created
**Stability:** In flux

---

## Module: Frontend

**Implementation state:** Planned
**Code location:** Not yet created
**Stability:** In flux

---

## Test Architecture

### Test Double

`crates/quercus-engine/tests/common/mod.rs` (142 lines) provides `RecordingPlayback` — a test double implementing `AudioPlayback` that:
- Records all operations as `AudioOp` enum variants (`Play`, `FadeOut`, `Stop`, `Fade`, `ExitLoop`)
- Tracks per-handle state via `Rc<RefCell<HashMap<u64, HandleState>>>`
- Exposes a `PlaybackController` for tests to simulate audio events (finish a handle, set position)

This pattern — recording playback with external controller — lets tests verify engine behavior at the audio boundary without real audio.

### Test File Mapping

| Test File | Scenario Group | Tests | Lines |
|-----------|---------------|-------|-------|
| `go_and_playhead.rs` | GO and Playhead Advancement | 6 | 115 |
| `panic.rs` | Panic | 5 | 160 |
| `then_behavior.rs` | Then Behavior (Cue Chaining) | 6 | 206 |
| `delay.rs` | Delay | 2 | 76 |
| `fade.rs` | Fade | 2 | 83 |
| `lock.rs` | Lock | 2 | 62 |
| `cue_groups.rs` | Cue Groups | 6 | 288 |
| `trim_loop.rs` | Trim/Loop + deferred group scenario | 4 | 160 |
| **Total** | | **33** | **1150** |

Plus 2 model unit tests in `quercus-model/src/lib.rs` = **35 total tests**.

### Test Composition

Tests are organized by scenario group, with each test mapping 1:1 to a scenario from `docs/scenarios.md`. The test double is shared via `mod common`. No test duplicates assertions from another — each earns its place by covering a distinct scenario.
