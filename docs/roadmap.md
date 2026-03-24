# Roadmap: Quercus

**Generated:** 2026-03-23
**Derived from:** System Design v1.0 (amended); ADR-001 through ADR-008

## Work Packages

### WP-A: IPC Bridge — Tauri Commands and Channels

**Objective:** Wire the Cue Engine and Show File to the frontend via Tauri's IPC mechanisms.

**Changes:**
- Tauri `#[command]` functions for: GO, Panic, Stop, Pause, Resume, Skip, Lock, Reorder, Save, Load, Import
- State streaming: 30Hz aggregated state via Tauri v2 Channel
- `CueEngineState` serializable snapshot type
- Error mapping to Tauri `InvokeError`

**Scenarios covered:** Tauri IPC Integration (2) — GO command flow, state streaming.

**Dependencies:** None — backend crates are complete.

---

### WP-B: Frontend — React UI with Storybook-Driven Development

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

**Dependencies:** WP-A (hard — needs IPC bridge for all communication)

---

## Dependency Graph

```
WP-B ──→ WP-A
```

**Classification key:**
- **Hard dependency (solid line):** Cannot build B without A — structural necessity.

| From | To | Classification | Reason |
|------|----|---------------|--------|
| WP-B → WP-A | Hard | Frontend communicates only through IPC Bridge |

## Transition States

### TS-1: Full Application (after WP-A + WP-B)

The complete Tauri desktop application. React frontend renders Live View and Edit View, communicates with the Rust backend via IPC. All 44 scenarios are verifiable through the UI. Storybook provides a component catalog with screenshot baselines and accessibility checks. The emergency operator can walk up to Live View and operate the show from the GO button and cue notes alone.

## Open Decision Points

- **30Hz state streaming + React rendering validation:** ADR-002 flags the Tauri v2 Channel at 30Hz as an unvalidated assumption, particularly on Windows. ADR-007 adds a second unvalidated assumption: React's virtual DOM rendering at 30Hz with memoization. A spike early in WP-A should validate both the IPC throughput and a React rendering test with 10+ active cue state objects. If React memoization proves insufficient, SolidJS is the named fallback (ADR-007).

- **Test audio output strategy:** Integration tests for Audio Playback need a `SpeakerOutput` implementation that doesn't produce audible output. Current approach: `#[ignore]` tests that require a real audio device. Future: null/capture output trait implementation.

## Completed Work Log

### Cycle 1: Rust Backend

**Derived from:** ADR-001 through ADR-008; Essay §001

| WP | Title | Commit | Status |
|----|-------|--------|--------|
| A | Cue Model — Domain Types | (multiple commits) | Complete |
| B | Audio Playback — kira Integration | `6e636e0` | Complete |
| C | Cue Engine — State Machine | (multiple commits) | Complete |
| D | Show File — Persistence and Sound Library | `da35a70` | Complete |

**Summary:**
- 4 crates: `quercus-model` (273 lines), `quercus-engine` (528 lines), `quercus-show` (305 lines), `quercus-audio` (232 lines)
- 39 tests in normal suite + 4 device-dependent integration tests
- 33 engine scenarios, 3 show file scenarios, 1 audio unit test — all passing
- Full backend operational: domain types → cueing state machine → show file persistence → kira audio output
- Reached TS-3 (Persistent Headless Engine): the engine can load a `.quercus` show file and play it programmatically

**Dependency graph (as-built):**
```
quercus-audio ──→ quercus-engine ──→ quercus-model
                                  ↗
              quercus-show ──────→
```
