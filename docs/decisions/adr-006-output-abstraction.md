# ADR-006: Trait-Based Speaker Output Abstraction

**Status:** Accepted

## Context

The research investigated multi-speaker routing for site-specific theater. Bluetooth A2DP supports only one reliable audio stream per physical adapter. Multiple USB dongles work on Linux/macOS but not reliably on Windows. Snapcast (WiFi-based network audio) is a more capable solution for multi-speaker setups.

The MVP uses the system default audio output. However, designing the output layer as a concrete binding to CPAL's default device would make future multi-output routing a breaking change.

## Decision

Define a `SpeakerOutput` trait in Rust that abstracts the audio destination. The MVP ships with a single implementation (`CpalDevice`) targeting the system default output. The trait boundary exists from the start so that future implementations (named CPAL devices, Snapcast nodes, Bluetooth dongles) can be added without redesigning the cue engine.

Each speaker output carries a `latency_offset_ms` field for per-device latency compensation. The cue engine fires cues early by this offset when routing to high-latency outputs. For the MVP, the default output has an offset of zero.

**Limitation:** The offset compensates for fixed latency but does not address jitter. Bluetooth A2DP has documented jitter of ±100-200ms, meaning offset compensation alone is insufficient for tight cue timing over Bluetooth. This is an inherent protocol limitation, not something the software can solve.

## Consequences

**Positive:**
- Future multi-output routing is additive, not a rewrite
- The trait boundary forces the cue engine to be output-agnostic from the start
- Per-device latency compensation is built into the model, not bolted on later

**Negative:**
- A trait boundary for a single implementation adds a small amount of indirection in the MVP
- The trait API must be designed without fully knowing the requirements of Snapcast or Bluetooth routing — it may need revision when those implementations arrive

**Neutral:**
- The MVP user never sees or configures speaker outputs — everything goes to the default device
