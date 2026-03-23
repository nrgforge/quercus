# ADR-007: React as Frontend Framework

**Status:** Accepted

## Context

ADR-001 selected Tauri v2 as the desktop shell and deferred the frontend framework choice. The system design (Frontend module) requires: real-time state rendering at 30Hz from the Tauri Channel, drag-and-drop for cue reordering and sound import, two distinct views (Live View for operators, Edit View for designers), and accessibility sufficient for the emergency operator UX bar (product discovery — usable without training).

Four frameworks were considered: React, Vue, Svelte, and SolidJS. All work with Tauri. The primary technical risks in Quercus are in the audio engine and cueing state machine, not the frontend — the frontend is a display layer (ADR-002). The user has production React experience.

## Decision

Use React (with TypeScript) as the frontend framework within Tauri's webview.

## Consequences

**Positive:**
- Mature ecosystem with well-maintained drag-and-drop libraries (dnd-kit) and broad community support. Vue and SolidJS have comparable drag-and-drop options; React's is preferred due to user familiarity with the ecosystem.
- Storybook has first-class React support (ADR-008). Storybook is effectively framework-neutral today — Vue, Svelte, and SolidJS are equally supported — so this is not a differentiator, but it means the React choice does not constrain the Storybook choice.
- Tauri has first-class React template and documentation
- User's existing React experience reduces frontend debugging friction — critical when AI-assisted development cannot visually verify output. This is the primary reason for selecting React over Svelte or SolidJS, which have technical advantages for high-frequency rendering.

**Negative:**
- Virtual DOM overhead is higher than Svelte or SolidJS for high-frequency state updates (30Hz). Manageable with memoization (`React.memo`, `useMemo`) but this is an unvalidated assumption — like the 30Hz Tauri Channel throughput (ADR-002 risk), it needs spike validation. The ADR-002 IPC spike should include a React rendering test. If memoization proves insufficient for 10+ active cues with per-cue progress bars, SolidJS's fine-grained reactivity is the fallback.
- Larger bundle size than Svelte. Acceptable in a desktop application where there is no network delivery cost.

**Neutral:**
- React server components are irrelevant in Tauri's context (no server). Standard client-side React applies. Some React ecosystem libraries assume full browser APIs not available in a webview (clipboard, file picker, certain drag events). Tauri provides native alternatives via commands — verify library compatibility before adding dependencies.
