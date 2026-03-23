# Behavior Scenarios

## Feature: GO and Playhead Advancement

### Scenario: GO fires the on-deck cue and advances the playhead
**Given** a cue list with cues [A, B, C] and the playhead on cue A
**When** the operator presses GO
**Then** cue A begins playing and the playhead advances to cue B

### Scenario: GO works when locked
**Given** a cue list with the lock enabled and the playhead on cue A
**When** the operator presses GO
**Then** cue A begins playing and the playhead advances (lock does not prevent playback — invariant #5)

### Scenario: GO in edit view behaves identically to live view
**Given** a cue list in edit view with the playhead on cue A
**When** the operator presses GO
**Then** cue A begins playing with identical behavior to live view (invariant #3)

### Scenario: GO on a placeholder cue with no sound
**Given** a cue list with a placeholder cue (no sound assigned) at the playhead
**When** the operator presses GO
**Then** the placeholder cue fires silently (completes immediately), and the playhead advances to the next cue (invariant #9)

### Scenario: Skip advances the playhead without firing
**Given** a cue list with the playhead on cue A
**When** the operator presses Skip
**Then** the playhead advances to cue B without firing cue A, and no sound plays

### Scenario: GO at the end of the cue list
**Given** a cue list with the playhead on the last cue
**When** the operator presses GO
**Then** the last cue fires, and the playhead has no on-deck cue (the cue list is exhausted)

## Feature: Panic

### Scenario: Panic fades all active cues
**Given** three cues [A, B, C] are currently active (playing simultaneously)
**When** the operator presses Panic
**Then** all three cues begin fading out over the configured panic duration

### Scenario: Second panic hard-stops during fade
**Given** a panic fade is in progress (cues are fading out)
**When** the operator presses Panic again
**Then** all active cues stop immediately with no fade — hard silence

### Scenario: Panic works regardless of lock state
**Given** the lock is enabled and cues are playing
**When** the operator presses Panic
**Then** all active cues begin fading out (invariant #2 — panic is unconditional)

### Scenario: Panic works regardless of view
**Given** the application is in edit view and cues are playing
**When** the operator presses Panic
**Then** all active cues begin fading out (invariant #2)

### Scenario: Panic resets the playhead
**Given** the playhead was on cue A, then the operator pressed GO three times (firing A, B, C)
**When** the operator presses Panic (and the panic resolves — fade completes or second press hard-stops)
**Then** the playhead resets to cue A (the position it was at before the sequence of GOs that produced the active cues)

## Feature: Then Behavior (Cue Chaining)

### Scenario: Then wait for GO holds the playhead
**Given** cue A has Then set to "wait for GO"
**When** cue A finishes playing
**Then** the playhead remains on the next cue and no cue fires until the operator presses GO

### Scenario: Then play next fires immediately
**Given** cue A has Then set to "play next" and cue B follows cue A
**When** cue A is triggered (by GO or by a Then chain)
**Then** cue B fires immediately after cue A starts, without waiting for cue A to finish

### Scenario: Then play next when this ends waits for completion
**Given** cue A has Then set to "play next when this ends" and cue B follows cue A
**When** cue A finishes playing (reaches its end point or trim end)
**Then** cue B fires immediately upon cue A's completion

### Scenario: Then play next after duration fires on a timer
**Given** cue A has Then set to "play next after 3s" and cue B follows cue A
**When** cue A is triggered
**Then** cue B fires exactly 3 seconds after cue A started, regardless of whether cue A is still playing

### Scenario: Then chains are deterministic
**Given** cue A (Then: play next) → cue B (Then: play next after 2s) → cue C (Then: wait for GO)
**When** the operator presses GO on cue A
**Then** cue A and cue B fire simultaneously, cue C fires 2 seconds later, and the playhead stops — identical on every execution (invariant #8)

### Scenario: Placeholder cue in a Then chain completes immediately
**Given** cue A (Then: play next when this ends) → placeholder cue P (no sound, Then: play next) → cue B
**When** cue A finishes playing
**Then** placeholder cue P fires silently and completes immediately, triggering cue B without perceptible delay (invariant #9)

## Feature: Delay

### Scenario: Delay holds before a cue starts
**Given** cue A has a delay of 2 seconds
**When** cue A is triggered (by GO or Then chain)
**Then** cue A waits 2 seconds before its sound begins playing

### Scenario: Delay combined with Then chain
**Given** cue A (Then: play next) → cue B (delay: 1.5s)
**When** the operator presses GO on cue A
**Then** cue A starts immediately, cue B is triggered immediately by the Then chain, but cue B's sound begins 1.5 seconds after being triggered

## Feature: Fade

### Scenario: Fade smoothly transitions volume
**Given** cue A is playing at full volume
**When** a fade targeting cue A is triggered (target volume: 0, duration: 3s, curve: linear)
**Then** cue A's volume transitions from full to zero over 3 seconds with a linear curve

### Scenario: Fade executes on the audio thread
**Given** cue A is playing and a fade is triggered with duration 5s
**When** the UI thread is blocked or running at a low frame rate
**Then** the fade continues smoothly without audible stepping or glitches (invariant #7)

### Scenario: Fade as a cue in the cue list
**Given** a cue list with: cue A (play sound), cue F (fade cue A to 0 over 4s)
**When** cue A is playing and the operator presses GO to fire cue F
**Then** cue A begins fading to zero over 4 seconds

## Feature: Cue Groups

### Scenario: Cue Group in-order mode advances on GO
**Given** a cue group G (mode: in order) containing children [C1, C2, C3]
**When** the operator presses GO to fire group G
**Then** child C1 fires, and subsequent GO presses advance through C2, then C3

### Scenario: Cue Group all-at-once mode fires all children
**Given** a cue group G (mode: all at once) containing children [C1, C2, C3]
**When** the operator presses GO to fire group G
**Then** C1, C2, and C3 all fire simultaneously

### Scenario: Cue Group completes when all children complete
**Given** a cue group G (mode: all at once, Then: play next) with children [C1 (5s), C2 (10s)] followed by cue D
**When** group G fires
**Then** cue D fires after 10 seconds (when C2, the last child, completes) — not after 5 seconds when C1 finishes (ADR-005)

### Scenario: Play next inside a group means next sibling
**Given** a cue group G (mode: in order) with children [C1 (Then: play next), C2, C3]
**When** C1 fires
**Then** C2 fires as the next sibling within group G — not the next cue after G in the top-level list (ADR-005)

### Scenario: Nested cue groups compose
**Given** a cue group G containing: child C1, nested group G2 containing [C2a, C2b], child C3
**When** G fires in order
**Then** C1 fires first, then G2 fires (executing C2a and C2b per G2's mode), then C3 fires after G2 completes

### Scenario: Active cues outside a group persist
**Given** cue X is playing (looping ambient sound) and a cue group G is on deck
**When** the operator presses GO to fire group G
**Then** cue X continues playing — group G does not stop or modify cue X (ADR-005)

### Scenario: Group with infinitely looping child never completes
**Given** a cue group G (mode: all at once, Then: play next) with children [C1 (loops infinitely), C2 (5s)]
**When** group G fires
**Then** C2 completes after 5 seconds but the group does not complete because C1 is still looping. The group's Then behavior does not fire until C1 is stopped or has Exit Loop applied.

## Feature: Trim and Loop

### Scenario: Trim sets start and end points
**Given** a cue referencing a 60-second sound with trim set to start at 10s, end at 25s
**When** the cue fires
**Then** the sound plays from the 10-second mark to the 25-second mark (15 seconds of audio)

### Scenario: Loop repeats the trimmed region
**Given** a cue with trim (10s to 25s) and loop count of 3
**When** the cue fires
**Then** the trimmed region plays 3 times (45 seconds total), then the cue completes

### Scenario: Exit Loop finishes the current iteration
**Given** a cue looping infinitely, currently in the middle of an iteration
**When** the operator triggers Exit Loop
**Then** the current loop iteration plays to its end, then the cue completes (no abrupt cut)

## Feature: Show File

### Scenario: Importing a sound copies it into the show file
**Given** a show file at `my-show.quercus/` and an external audio file at `~/Downloads/thunder.wav`
**When** the designer imports `thunder.wav`
**Then** the file is copied to `my-show.quercus/sounds/thunder.wav` and the cue references the bundled copy, not the original path (invariant #4)

### Scenario: Show file works on a different machine
**Given** a show file created on Machine A containing cues referencing sounds
**When** the show file directory is copied to Machine B and opened
**Then** all cues play correctly with no missing file errors (invariant #4)

### Scenario: Sound library files are bundled in the show file
**Given** a show file with sounds in the sound library (curated but not placed in any cue)
**When** the show file is copied to another machine
**Then** the sound library files are present and available for the designer to place into cues

## Feature: Lock

### Scenario: Lock prevents cue edits
**Given** the lock is enabled
**When** the designer attempts to reorder, delete, or modify a cue's properties
**Then** the action is prevented — the cue list is unchanged

### Scenario: Lock does not prevent playback
**Given** the lock is enabled
**When** the operator presses GO, Panic, Stop, Pause, or Resume
**Then** the playback action executes normally (invariant #5)

## Feature: Import and Sound Library

### Scenario: Drag-and-drop import adds to sound library
**Given** the designer drags an audio file from the OS file manager onto the application
**When** the file is dropped
**Then** the sound is copied into the show file's library folder and appears in the sound library panel

### Scenario: Sound from library placed into cue list
**Given** a sound exists in the sound library
**When** the designer drags it onto a position in the cue list
**Then** a new cue is created at that position referencing the sound

## Feature: Component-Driven Frontend

### Scenario: GO button is visually dominant in Live View
**Given** the Live View is rendered
**When** a non-technical person glances at the screen
**Then** the GO button is the largest interactive element, visually dominant, and identifiable without reading labels (invariant #1; emergency operator UX bar)

### Scenario: Cue note is visible without interaction
**Given** the Live View is rendered with an on-deck cue that has a cue note
**When** the operator looks at the screen
**Then** the cue note text is visible in the default viewport without scrolling, clicking, or hovering

### Scenario: CueRow states are visually distinguishable
**Given** a CueRow component rendered in its meaningful states: on-deck, playing, paused, placeholder, and locked
**When** the states are compared side by side
**Then** each state is visually distinguishable from every other state without reading text labels

### Scenario: Drag-and-drop reorder in Edit View
**Given** the Edit View is rendered with cues [A, B, C] and the lock is off
**When** the designer drags cue C above cue A
**Then** the cue list order becomes [C, A, B] and the reorder action is dispatched to the Cue Engine via IPC

### Scenario: Edit View controls disabled when locked
**Given** the Edit View is rendered with the lock enabled
**When** the designer attempts to drag-reorder, delete, or modify cue properties
**Then** all edit controls are visually disabled and no edit actions are dispatched (invariant #5)

### Scenario: All stakeholder-facing components pass accessibility checks
**Given** all Storybook stories for stakeholder-facing components (Live View, Edit View, GO button, cue list, active cue dashboard)
**When** axe-core runs against each story
**Then** zero WCAG 2.1 AA violations are reported

### Scenario: Screenshot regression detects unintended visual change
**Given** Playwright screenshot baselines exist for approved Storybook stories
**When** a code change modifies a component's rendered output without updating the baseline
**Then** the Playwright screenshot comparison test fails, flagging the difference

## Feature: Integration — Tauri IPC to Audio Engine

### Scenario: GO command flows from frontend to Rust engine
**Given** the frontend is rendered in Tauri's webview and the Rust audio engine is initialized
**When** the operator presses GO in the UI (triggering a Tauri invoke command)
**Then** the Rust engine receives the GO command and fires the on-deck cue with sub-50ms latency from keypress to sound output

### Scenario: Playback state streams from Rust engine to frontend
**Given** three cues are active in the Rust audio engine
**When** 33ms elapses (one 30Hz update cycle)
**Then** the frontend receives an aggregated state update containing playback position, volume, and status for all three active cues
