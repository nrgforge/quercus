# Field Guide: Quercus

**Generated:** 2026-03-23
**Derived from:** System Design v1.0 (amended), current implementation

## How to Use This Guide

This guide maps the system design's modules to their current implementation state. It is a reference — consult the entry for the module you're working in or exploring. For the overall architecture, read the system design. For routing to the right document, read ORIENTATION.md.

---

## Module: Cue Model

**Implementation state:** Complete (WP-A + WP-D additions)
**Code location:** `crates/quercus-model/src/lib.rs` (273 lines)
**Stability:** Settled

### Domain Concepts in Code

| Concept | Code Manifestation | Location |
|---------|-------------------|----------|
| Cue | `pub struct Cue` | `quercus-model/src/lib.rs:102` |
| Cue List | `pub struct CueList` | `quercus-model/src/lib.rs:218` |
| Cue Identifier | `pub struct CueId(String)` | `quercus-model/src/lib.rs:4` |
| Then | `pub enum Then { WaitForGo, PlayNext, PlayNextWhenEnds, PlayNextAfter(f64) }` | `quercus-model/src/lib.rs:18` |
| Cue Action | `pub enum CueAction { PlaySound, Placeholder, Fade{..}, Group{..} }` | `quercus-model/src/lib.rs:46` |
| Curve | `pub enum Curve { Linear }` | `quercus-model/src/lib.rs:31` |
| Cue Group (type) | `CueAction::Group { mode: GroupMode, children: Vec<Cue> }` | `quercus-model/src/lib.rs:60` |
| Group Mode | `pub enum GroupMode { InOrder, AllAtOnce }` | `quercus-model/src/lib.rs:37` |
| Sound | `pub struct Sound(String)` — relative path within show file | `quercus-model/src/lib.rs:69` |
| Trim | `pub struct Trim { start: f64, end: f64 }` | `quercus-model/src/lib.rs:82` |
| Loop Count | `pub enum LoopCount { Once, Times(u32), Infinite }` | `quercus-model/src/lib.rs:91` |
| Delay (value) | `pub delay: f64` field on `Cue` | `quercus-model/src/lib.rs:110` |
| Placeholder Cue | `Cue::placeholder()` constructor + `CueAction::Placeholder` | `quercus-model/src/lib.rs:132` |
| Fade (parameters) | `CueAction::Fade { target, target_volume, duration, curve }` | `quercus-model/src/lib.rs:53` |

### Design Rationale

This module exists to be the shared vocabulary layer — pure data types with no runtime behavior. Every other Rust module speaks in these types. Provenance: Invariants #1, #6, #8, #9; ADR-003; ADR-005.

Key design choices:
- **`CueAction` enum** rather than boolean flags — models what a cue does when fired. Extensible for future action types.
- **Groups are recursive** via `CueAction::Group { children: Vec<Cue> }` — nesting composes naturally.
- **Builder pattern** for optional properties — `Cue::new().with_sound().with_trim().with_loop().with_delay()` keeps constructors clean.
- **`Sound(String)` newtype** — wraps a relative path (e.g., `"sounds/thunder.wav"`) ensuring type safety at the audio boundary.
- All types derive `Serialize`/`Deserialize` (needed by Show File) and `PartialEq` (needed by Group's `Vec<Cue>` and roundtrip tests).

### Not Yet Implemented

- `Section` type (design document lists it, not needed for current scenarios)
- `CueNote` type
- Cue identifier uniqueness validation (invariant #6 — enforcement not yet built)

### Key Integration Points

- **Cue Engine** — consumes all types. Engine owns the runtime semantics; model owns the shapes.
- **Audio Playback** — `play()` receives a `&Cue` carrying `Sound`, `Trim`, `LoopCount`. `fade()` receives a `Curve`.
- **Show File** — serializes/deserializes `CueList` (and transitively all contained types) via serde.

---

## Module: Cue Engine

**Implementation state:** Complete (WP-C scope — all 33 engine scenarios passing)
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
- **Audio Playback** (trait) — engine calls commands (`play`, `fade`, `stop`, `exit_loop`) and polls queries (`state`, `position`) through this trait. In tests, `RecordingPlayback` (test double) implements it. In production, `KiraPlayback` wraps kira.
- **IPC Bridge** (future) — will call engine methods and stream `tick()` state snapshots to the frontend.

---

## Module: Audio Playback

**Implementation state:** Complete (WP-B)
**Code location:** Trait in `crates/quercus-engine/src/playback.rs` (28 lines); implementation in `crates/quercus-audio/src/lib.rs` (232 lines)
**Stability:** Settled — trait is stable, kira wrapper works end-to-end

### Domain Concepts in Code

| Concept | Code Manifestation | Location |
|---------|-------------------|----------|
| AudioPlayback (trait) | `pub trait AudioPlayback` — 5 commands + 2 queries | `quercus-engine/src/playback.rs:18` |
| PlaybackHandle | `pub struct PlaybackHandle(pub u64)` | `quercus-engine/src/playback.rs:4` |
| PlaybackState | `pub enum PlaybackState { Playing, Stopped }` | `quercus-engine/src/playback.rs:8` |
| KiraPlayback | `pub struct KiraPlayback` — wraps `AudioManager` | `quercus-audio/src/lib.rs:19` |
| Trim → slice | `sound_data.slice(trim.start..trim.end)` | `quercus-audio/src/lib.rs:85` |
| Loop → loop_region | `sound_data.loop_region(..)` | `quercus-audio/src/lib.rs:93` |
| Times(n) tracking | Position-wrap detection in `state()` | `quercus-audio/src/lib.rs:199-212` |
| Fade → tween | `handle.set_volume(Decibels, Tween)` | `quercus-audio/src/lib.rs:143-150` |
| Exit Loop | `handle.set_loop_region(None)` | `quercus-audio/src/lib.rs:187` |

### Design Rationale

The `AudioPlayback` trait lives in the engine crate because the engine defines the contract it needs. The real implementation (`KiraPlayback`) lives in `quercus-audio`, depending on both `quercus-model` (for `Cue`, `Curve` types) and `quercus-engine` (for the `AudioPlayback` trait).

Key implementation choices:
- **`slice()` for trim** — kira's `StaticSoundData::slice(start..end)` makes the sliced region the "whole sound." No position monitoring needed for trim end.
- **Interior mutability via `RefCell`** — the trait takes `&self` (needed by engine's ownership model), but kira's `AudioManager` requires `&mut self`. `RefCell` provides the necessary interior mutability for single-threaded access.
- **Linear→dB conversion** — the engine works in linear volume (0.0–1.0); kira works in decibels. `KiraPlayback` handles the conversion: `20 * log10(amplitude)` with a -60dB floor.
- **Invariant #7 structurally guaranteed** — fades delegate to kira's `Tween` system, which runs on the audio thread. No application-side polling for fade progress.
- **`Times(n)` loop tracking** — kira only supports infinite loops natively. `KiraPlayback` tracks remaining iterations via position-wrap detection in `state()`, clearing the loop region after all iterations complete.

### Not Yet Implemented

- `SpeakerOutput` trait (ADR-006 — abstraction for output device selection)
- Sound preloading (load sounds into memory at show open time)
- Latency offset compensation

### Key Integration Points

- **Cue Engine** — the only consumer of the `AudioPlayback` trait
- **Cue Model** — `play()` receives a `&Cue` (carrying Sound, Trim, LoopCount); `fade()` receives a `Curve`
- **Show File** — `KiraPlayback` resolves `Sound` paths relative to the show root. The show root is provided at construction time.

---

## Module: Show File

**Implementation state:** Complete (WP-D — all 3 show file scenarios passing)
**Code location:** `crates/quercus-show/src/lib.rs` (305 lines)
**Stability:** Settled

### Domain Concepts in Code

| Concept | Code Manifestation | Location |
|---------|-------------------|----------|
| Show File | `pub struct ShowFile { root: PathBuf }` | `quercus-show/src/lib.rs:15` |
| Create show | `ShowFile::create(root)` → creates dirs + empty show.json | `quercus-show/src/lib.rs:52` |
| Open show | `ShowFile::open(root)` → validates show.json exists | `quercus-show/src/lib.rs:65` |
| Save cue list | `ShowFile::save(&self, cue_list)` → JSON serialization | `quercus-show/src/lib.rs:82` |
| Load cue list | `ShowFile::load(&self)` → JSON deserialization | `quercus-show/src/lib.rs:89` |
| Import sound | `ShowFile::import_sound(path)` → copies to `sounds/`, returns `Sound` | `quercus-show/src/lib.rs:98` |
| Sound library | `import_to_library()`, `library()` | `quercus-show/src/lib.rs:113, 126` |
| Resolve sound | `ShowFile::resolve_sound(sound)` → absolute path | `quercus-show/src/lib.rs:142` |

### Design Rationale

The show file is a **directory bundle** (`.quercus/`) containing:
- `show.json` — serialized `CueList`
- `sounds/` — audio files referenced by cues
- `library/` — curated sounds not yet placed in cues

Key choices:
- **Copy, not move** on import (invariant #4) — the original file is left intact.
- **Relative paths** in `Sound` references — ensures portability. A show file directory can be copied between machines and all paths resolve.
- **JSON serialization** via `serde_json::to_string_pretty` — human-readable, debuggable. Performance is not a concern (show files are small, loaded once).
- **`ShowError` enum** — wraps `std::io::Error` and `serde_json::Error` with `From` impls for `?` ergonomics.

### Key Integration Points

- **Cue Model** — `CueList` is the serialized/deserialized type. `Sound` is returned from `import_sound()`.
- **Audio Playback** — `KiraPlayback::new(show.root())` uses the show root to resolve Sound paths.
- **IPC Bridge** (future) — will call `ShowFile` methods for save/load/import.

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

| Crate | Test File | Scenario Group | Tests |
|-------|-----------|---------------|-------|
| quercus-engine | `go_and_playhead.rs` | GO and Playhead Advancement | 6 |
| quercus-engine | `panic.rs` | Panic | 5 |
| quercus-engine | `then_behavior.rs` | Then Behavior (Cue Chaining) | 6 |
| quercus-engine | `delay.rs` | Delay | 2 |
| quercus-engine | `fade.rs` | Fade | 2 |
| quercus-engine | `lock.rs` | Lock | 2 |
| quercus-engine | `cue_groups.rs` | Cue Groups | 6 |
| quercus-engine | `trim_loop.rs` | Trim/Loop + deferred group scenario | 4 |
| quercus-model | `lib.rs` (inline) | Model unit tests | 2 |
| quercus-show | `lib.rs` (inline) | Show File scenarios | 3 |
| quercus-audio | `lib.rs` (inline) | dB conversion (unit) | 1 |
| quercus-audio | `lib.rs` (inline, `#[ignore]`) | kira integration (need audio device) | 4 |
| **Total** | | | **39 + 4 ignored** |

### Test Composition

Tests are organized by scenario group, with each test mapping 1:1 to a scenario from `docs/scenarios.md`. The test double is shared via `mod common`. No test duplicates assertions from another — each earns its place by covering a distinct scenario.

The `quercus-audio` integration tests are `#[ignore]` because they require a real audio device. Run them with `cargo test -p quercus-audio -- --ignored`. They verify: play/stop state transitions, fade-out completion, exit-loop termination, and graceful error on missing files.
