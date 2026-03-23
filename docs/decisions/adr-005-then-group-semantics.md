# ADR-005: Then Behavior and Cue Group Interaction Semantics

**Status:** Accepted

## Context

The domain model defines Then as the behavior that follows a cue's action, and Cue Groups as composable containers with playback modes (in order, all at once, as a playlist). The open question: how does Then interact with Cue Groups, especially nested ones?

Two aspects need resolution:
1. When does a Cue Group's own Then behavior fire?
2. What does "play next" mean for a cue inside a group?

Active cues from outside a group (e.g., a looping ambient sound started before the group) continue playing underneath a group's execution — groups do not implicitly stop external sounds.

Invariant #8 requires deterministic chaining: the same cue list state and trigger sequence must always produce the same result.

## Decision

**A Cue Group completes when all its children have completed.** The group's own Then behavior fires only after every child cue has finished (or been stopped). This applies recursively to nested groups — a parent group waits for all descendants.

**"Play next" inside a group means the next sibling within the group.** When a child cue's Then is "play next," it advances to the next child of the same parent group, not the next cue in the top-level cue list. When the last child in a group completes, the group itself completes, and the group's Then behavior takes over.

**"All at once" groups fire all children simultaneously on a single GO.** Each child runs independently. The group completes when the last child finishes.

**"In order" groups scope the playhead to their children.** When an "in order" group is the active context, GO advances through the group's children rather than the top-level cue list. This refines invariant #1: GO always fires the on-deck cue and advances the playhead, but the playhead's scope narrows to the innermost active "in order" group. When the group completes, scope returns to the parent.

**"As a playlist" groups auto-advance through all children.** Like "in order" but without requiring GO between children. Optional crossfade between children.

**Active cues from outside the group are unaffected.** Starting a group does not stop, pause, or modify any active cue that was started independently. Layers persist across group boundaries.

## Consequences

**Positive:**
- Deterministic: the completion of a group is well-defined (all children done), satisfying invariant #8
- Composable: nested groups work by the same rule at every level
- Layers are preserved: ambient sounds, music underscore, and other long-running cues are not interrupted by group execution

**Negative:**
- A group with an infinitely looping child will never complete — its Then behavior will never fire. The designer must use Exit Loop or Stop to resolve this. This is correct behavior but may surprise new users.
- "Play next" having different scope inside vs. outside a group adds a mental model complexity: the designer must understand containment to predict sequencing

**Neutral:**
- The future GOTO cue (meta-loops, domain model open question) would need to specify scope — whether it targets a cue within the current group or at the top level. This ADR does not preclude either approach.
