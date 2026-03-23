# ADR-003: Plain Language Vocabulary Over QLab Terminology

**Status:** Accepted

## Context

QLab's vocabulary (pre-wait, post-wait, auto-continue, auto-follow, devamp) is the industry standard among professional sound designers. Product discovery identified that Quercus's primary audience — community theater volunteers, school tech crews, first-time operators — is unlikely to have QLab experience (QLab runs only on macOS and costs $499+, putting it outside the reach of most community organizations). The assumption inversion "What if QLab's terms confuse people who've never used QLab?" supported prioritizing plain language to reduce the learning curve. This is a product hypothesis, not validated user research.

The emergency operator stakeholder (someone who has never touched the software but needs to run a show) sets an additional UX bar: the interface must be understandable without training.

## Decision

Quercus uses plain language for all user-facing terminology:

| Quercus Term | QLab Equivalent | Why |
|---|---|---|
| Delay | Pre-wait | Says what it does |
| Then: wait for GO | Continue mode: Do Nothing | Self-describing |
| Then: play next | Auto-Continue (0s post-wait) | Self-describing |
| Then: play next when this ends | Auto-Follow | Self-describing |
| Then: play next after [duration] | Auto-Continue (with post-wait) | Self-describing |
| Exit Loop | Devamp | Plain English |
| On deck | Standing by | Colloquial, widely understood |
| Section | N/A (QLab uses cue list names) | Organizational container |
| Cue Group | Group cue | Anchored to domain |

QLab terminology may appear in documentation or tooltips as cross-references ("also known as 'pre-wait' in QLab") but is never the primary label in the UI.

## Consequences

**Positive:**
- Lower learning curve for non-technical operators
- The "Then" framing makes cue sequencing self-documenting — a designer can read a cue's behavior without memorizing mode names
- Supports the emergency operator scenario — labels are understandable without training

**Negative:**
- Professional sound designers migrating from QLab must learn new terms for familiar concepts
- Community discussions and tutorials may use QLab vocabulary, creating a translation burden

**Neutral:**
- The domain model and codebase use the Quercus vocabulary exclusively. QLab terms do not appear in type names, variable names, or internal documentation.
