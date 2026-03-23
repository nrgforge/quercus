# Domain Model: Quercus

*2026-03-23*

## Concepts (Nouns)

| Term | Definition | Product Origin | Related Terms |
|------|-----------|----------------|---------------|
| **Cue** | A single action in a show: play a sound, fade a running sound, or wait. The atomic unit of the cue list. | "Cue" (all stakeholders) | Cue List, Cue Group, Active Cue |
| **Cue List** | An ordered sequence of cues representing everything that happens in a show. The playhead advances through it. | "Cue list" (all stakeholders) | Cue, Playhead, Show File |
| **Playhead** | The pointer to the on-deck cue — the next cue that will fire when GO is pressed. Advances automatically after each GO. | "On deck" (operator) | Cue List, GO |
| **Active Cue** | A cue currently playing, fading, or paused. Multiple cues may be active simultaneously (layered sound). | "Playing / Active" (operator) | Cue, Fade, Panic |
| **Cue Group** | A container of child cues with a playback behavior: in order, all at once, or as a playlist. Composable — a cue group can contain other cue groups, enabling nested orchestration. | "Cue Group" (designer) | Cue, Section |
| **Section** | A named container that organizes cues into logical divisions of a show: pre-show, acts, intermission, post-show, or any user-defined grouping. Composable — sections can nest within sections (e.g., Act 1 contains Scene 1, Scene 2). Has no playback behavior — purely for human navigation. | "Scene" (designer) — generalized | Cue, Cue Group, Show File |
| **Cue Note** | Free-text instructions attached to a cue, visible in live view. Tells the operator when to press GO. | "Cue note" (both) | Cue |
| **Sound** | An audio file (WAV, MP3, OGG, FLAC, AAC, AIFF) loaded into the system. A cue references a sound; the sound is not the cue. | — | Cue, Sound Library, Trim |
| **Trim** | Non-destructive start and end points within a sound. Only the trimmed region plays; the original file is unmodified. | — | Sound |
| **Fade** | A smooth volume transition applied to an active cue over a specified duration, with a configurable curve. Executes on the audio thread, not the UI thread. | "Fade" (designer) | Active Cue, Curve |
| **Curve** | The shape of a fade's volume transition: linear, ease-in/ease-out, or custom. | — | Fade |
| **Delay** | A wait time before a cue's action starts, counted from the moment the cue is triggered. | "Delay" (designer) | Cue, Then |
| **Then** | The behavior that follows a cue's action. One of: *wait for GO*, *play next*, *play next when this ends*, *play next after [duration]*. | "Then" (designer) | Cue, Playhead |
| **Show File** | A self-contained bundle of all cue lists, cue data, and referenced sound files for one production. Transferable between machines. | "Show file" (both) | Cue List, Sound |
| **Sound Library** | A per-show collection of sounds available for use but not yet placed in the cue list. The designer's palette during rehearsal. Bundled in the show file — each show has its own library. | "Sound library" (designer) | Sound, Show File |
| **Placeholder Cue** | A cue holding position and timing in the sequence before a sound is assigned. Fires silently (or skips) if no sound is attached. Used during tech rehearsal to reserve a slot. | "Placeholder cue" (designer) | Cue, Cue Note |
| **Lock** | A toggle that prevents accidental edits to the cue list. Does not affect playback controls. | "Lock" (both) | — |
| **Live View** | The operator-focused display: GO button, on-deck cue, active cues, cue notes. Designed for glancing, not reading. | "Live view" (operator) | Edit View, Playhead, Active Cue |
| **Edit View** | The designer-focused display: all cue properties, drag-and-drop, timing, trim, organization. | "Edit view" (designer) | Live View |
| **Speaker Output** | An abstracted audio destination (local device, Bluetooth dongle, network node). Future concept — MVP uses the system default output. | — | Sound, Active Cue |

## Actions (Verbs)

| Action | Actor | Subject | Description |
|--------|-------|---------|-------------|
| **GO** | Operator | Playhead / Cue | Fire the on-deck cue and advance the playhead to the next cue. The primary interaction. |
| **Panic** | Operator | All Active Cues | Stop all active cues. First press: fade out over a configurable duration. Second press during fade: hard stop immediately. |
| **Play** | System | Cue → Sound | Begin audio playback of a cue's referenced sound, respecting trim, volume, delay, and loop settings. |
| **Stop** | Operator / System | Active Cue | Halt a specific active cue's playback. |
| **Pause** | Operator | Active Cue | Suspend a specific active cue, preserving its playback position. |
| **Resume** | Operator | Active Cue | Continue a paused cue from where it stopped. |
| **Fade** | Designer / System | Active Cue | Smoothly transition an active cue's volume to a target over a duration with a specified curve. |
| **Loop** | System | Active Cue | Repeat the trimmed region of a sound for a specified count or indefinitely. |
| **Exit Loop** | Operator | Active Cue | End the current loop iteration and let the sound finish naturally. Graceful, not abrupt. |
| **Import** | Designer | Sound → Sound Library / Cue List | Bring an audio file into the system via drag-and-drop or file browser. |
| **Lock** | Designer / Operator | Cue List | Toggle the lock state, preventing or allowing edits. |
| **Reorder** | Designer | Cue | Move a cue to a different position in the cue list. |
| **Skip** | Operator | Playhead | Advance the playhead past the on-deck cue without firing it. |

## Relationships

- **Show File** has one or more **Cue Lists**
- **Show File** contains a **Sound Library**
- **Cue List** has many **Cues** (ordered)
- **Cue List** has one **Playhead**
- **Cue** references zero or one **Sounds** (zero = placeholder cue)
- **Cue** has zero or one **Cue Notes**
- **Cue** has one **Then** behavior
- **Cue** has zero or one **Delays**
- **Cue Group** is a **Cue** that contains child **Cues** or nested **Cue Groups**
- **Cue Group** has a playback mode: *in order*, *all at once*, or *as a playlist*
- **Show File** has one or more **Sections** (top-level organizational containers)
- **Section** contains **Cues**, **Cue Groups**, or nested **Sections** (composable, organizational only, no playback effect)
- **Cue Group** contains **Cues** or nested **Cue Groups** (composable, playback behavior applies at each level)
- **Fade** targets one **Active Cue**
- **Fade** has one **Curve**
- **Sound** has zero or one **Trims**
- **Active Cue** is a **Cue** that is currently playing, fading, or paused
- **Sound Library** has many **Sounds**
- **GO** fires the **Cue** at the **Playhead** and advances the **Playhead**

## Invariants

1. **GO is unconditional.** GO always fires the on-deck cue and advances the playhead. It works in both live view and edit view, whether locked or unlocked. There is no state in which GO is disabled while the application is running. When an "in order" cue group is the active context, the playhead scopes to that group's children — GO advances within the group until it completes, then scope returns to the parent (see ADR-005).

2. **Panic is unconditional.** Panic always stops all active cues. It must work regardless of application state, view, lock status, focus, or modal dialogs. First press fades; second press hard-stops.

3. **Playback is view-independent.** A cue plays identically in edit view and live view. There is no "preview" vs. "real" distinction. What the designer hears while building is exactly what the operator hears during the show.

4. **Show files are self-contained.** A show file bundles all referenced sounds. A show file transferred to a different machine must work without missing files or broken references.

5. **Lock prevents edits, never playback.** Lock disables cue modification (reorder, delete, property changes) but never disables GO, panic, stop, pause, resume, or any playback action.

6. **Cue identifiers are unique within a cue list.** Cue identifiers can be any text (numbers, letters, names) but must be unique within their cue list.

7. **Fades execute on the audio thread.** A fade's volume transition must not depend on UI frame rate, IPC timing, or application thread scheduling. It executes sample-accurately on the audio thread.

8. **Then behaviors chain deterministically.** When a cue's Then behavior triggers the next cue, the result must be identical every time — same sounds, same timing, same order. The cueing state machine is deterministic given the same cue list state and trigger sequence.

9. **A placeholder cue holds its position.** A placeholder cue occupies a position in the cue list and participates in playhead advancement and Then chains. If it has no sound, it fires silently (completing immediately) rather than being skipped.

## Resolved Questions

- **Scenes are separate containers, renamed to "Sections."** Sections are named containers (pre-show, Act 1, intermission, Act 2, post-show, or any user-defined grouping). Not limited to theatrical scenes — the term "Section" accommodates the full structure of a show. *(Resolved: 2026-03-23)*

- **Sound library is per-show.** Bundled in the show file. Each show has its own library. Keeps the show file self-contained and aligns with invariant #4. *(Resolved: 2026-03-23)*

- **"Exit loop" is the term for graceful loop exit.** Clear enough. QLab's "devamp" is jargon. *(Resolved: 2026-03-23)*

## Open Questions

- **How does the "Then" model interact with Cue Groups?** A Cue Group that plays "in order" has its own internal sequencing. Does the group's Then behavior fire after all children complete, or after the first child? What does "play next" mean when the current cue is inside a group? Active cues from outside a group (e.g., a looping ambient sound) continue playing underneath a group's execution. *(Source: reflections — cueing state machine complexity)*

- **Power vs. simplicity: how much timing complexity to expose by default?** The "Then" framing simplifies QLab's continue modes, but delay, then, fade, and loop on every cue is still a lot of knobs. Should some be hidden behind an "advanced" toggle, or does that create discoverability problems? *(Source: product discovery — value tension)*

- **Can both QLab vocabulary and plain language coexist?** Professional users migrating from QLab expect "pre-wait" and "auto-follow." Quercus uses "delay" and "then." Should tooltips, documentation, or a preference toggle bridge the two vocabularies? *(Source: product discovery — value tension)*

- **GOTO cues and meta-loops (future).** A Then behavior could target a specific cue by identifier ("then: go to cue 24") rather than just "play next." This would enable backward jumps that create meta-loops at the cue list level — e.g., structuring a piece of music as intro → verse → chorus → go to verse, advance after N iterations. Requires iteration tracking and an exit condition. Not MVP, but the Then model and Cue Group nesting should not preclude this. *(Source: user, 2026-03-23)*

- **Per-cue muting in edit mode.** During show design, the operator may want to mute individual cues/channels to isolate and audition specific layers of a soundscape. Standard in DAWs and QLab. Sits at the intersection of Cue Engine state (which cues are muted) and Audio Playback (skip playback calls for muted cues). Not MVP — park until the editing workflow is better understood. *(Source: user, 2026-03-23)*

## Amendment Log

| # | Date | Invariant | Change | Propagation |
|---|------|-----------|--------|-------------|
| 1 | 2026-03-23 | Invariant #1 | Refined: GO playhead scope narrows to innermost active "in order" cue group | ADR-005 |
