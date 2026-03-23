# Reflections: Theater Sound Cueing Landscape
*2026-03-23*

## Why the gap exists

The market dynamics explain the absence of a good open-source option better than any technical barrier. QLab has cornered the higher-budget segment (universities, regional theaters, touring productions) — these organizations can afford a Mac and a $499 license. Commercial Windows solutions (SCS at $62-$268) fill the mid-tier. Below that, smaller organizations resort to ad hoc solutions: running cues manually in Reaper, building one-off scripts, or using consumer soundboard apps. The gap isn't that no one *could* build this — it's that the people who understand the problem well enough (professional sound designers) are already using QLab, and the people who feel the pain most acutely (community theaters, small touring companies) don't have the technical resources to build software.

## "Not a hard problem" — where the complexity actually lives

Audio playback is a solved problem. Mixing, fading, format decoding — libraries handle this. The real complexity is in the **cueing state machine**: GO-stack advancement, the timing engine for auto-follow/auto-continue chains, fade cues that target already-running sounds, group modes that nest these behaviors, and panic interruption that must work unconditionally across all of the above. This isn't unsolved — Linux Show Player proves it's buildable — but it's the kind of state management that demands precision. A theater operator's trust depends on the software doing exactly what was programmed, every time, under live performance pressure.

## Broader than theater

The initial framing was "community theater sound cueing." The research surfaced a broader positioning: open-source, free, performance cueing for live events. Conferences, worship services, immersive installations, escape rooms, haunted houses, live art — anywhere someone needs to trigger sequenced audio reliably. "Quercus: open-source sound cueing for live events" is a larger addressable audience than "QLab alternative."

## Go vs. Rust — confirmed

The Go question was worth asking. The answer is clear: garbage collection is disqualifying for real-time audio threads. Rust's ownership model isn't just a preference — it's what enables kira's lock-free audio architecture. The language choice follows from the technical requirement, not the other way around.

## Open question for domain modeling

The essay describes the cueing model in terms of QLab's vocabulary (pre-wait, post-wait, auto-continue, auto-follow, devamp). Is this the right vocabulary for Quercus, or should the domain model find its own terms? QLab's terminology is industry-standard but carries assumptions about interaction patterns that may not all transfer. This should be explored in the domain modeling phase.
