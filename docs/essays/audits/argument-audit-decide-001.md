# Argument Audit Report

**Audited documents:** ADR-001 through ADR-006 (`/Users/nathangreen/Development/quercus/docs/decisions/`)
**Primary evidence source:** `/Users/nathangreen/Development/quercus/docs/essays/001-theater-sound-cueing-landscape.md`
**Domain model:** `/Users/nathangreen/Development/quercus/docs/domain-model.md`
**Date:** 2026-03-23

---

## Summary

- **Argument chains mapped:** 9
- **Issues found:** 9 (1 P1, 5 P2, 3 P3)

### Argument Chains Mapped

1. Essay gap analysis → ADR-001 (cross-platform desktop shell choice)
2. Essay latency measurements → ADR-001 (Electron vs. Tauri bundle size comparison)
3. Essay latency measurements → ADR-002 (Web Audio API rejection)
4. Essay kira evaluation → ADR-002 (kira selection, invariants #7 and #8)
5. Essay landscape gap + domain model stakeholder framing → ADR-003 (plain language vocabulary)
6. Domain model invariant #4 → ADR-004 (self-contained show file)
7. ADR-004 directory vs. archive choice (no direct essay backing — internal reasoning)
8. Domain model Then + Cue Group open question → ADR-005 (Then/group interaction semantics)
9. Essay multi-speaker routing findings → ADR-006 (trait-based output abstraction)

---

## Issues

### P1 — Must Fix

---

**Issue 1.1**

- **Location:** ADR-001, Context section; ADR-002, Consequences (Positive)
- **Claim:** ADR-001 states that Tauri v2 Channels provide "a streaming mechanism suitable for real-time playback state updates." ADR-002's Consequences confirm this: "Playback state (positions, levels, active cue status) streams back to the frontend via Tauri v2 Channels at 30Hz."
- **Evidence gap:** The essay (section "Tauri Integration") makes the same claim and asserts that Channels are "designed for high-throughput binary data, unlike the event system which is not optimized for low-latency updates." However, no benchmark, citation, or source measurement appears in the essay for Channel throughput or latency at 30Hz under production conditions. The claim that the event system is "not optimized for low-latency updates" is presented as fact without a supporting reference. ADR-001 and ADR-002 both inherit this unsupported assertion. The IPC invoke latency mentioned in the essay ("sub-millisecond for small payloads on macOS; somewhat higher on Windows") is also unattributed — "somewhat higher" is not a usable bound for a real-time display loop. The ADRs do not surface this uncertainty.
- **Recommendation:** Either cite a measurement or source for Channels' suitability at 30Hz, or add a noted risk in ADR-001's Consequences: "Channel throughput under production load has not been benchmarked; this should be validated during the first audio-UI integration spike." The vague "somewhat higher on Windows" should be bounded or flagged as an open risk. The P1 classification is warranted because this assumption underlies the architectural separation between the Rust backend and the frontend display loop — if Channels introduce unexpected latency or jitter, the 30Hz polling model may need redesign.

---

### P2 — Should Fix

---

**Issue 2.1**

- **Location:** ADR-001, Context section
- **Claim:** "LivePlay's Electron approach produces 150-210MB binaries and bundles a full Chromium instance."
- **Evidence gap:** The essay does not cite this figure. The 150-210MB range appears nowhere in the research essay. The essay notes only that Tauri "leverages the OS-provided webview, producing significantly smaller binaries" without a concrete comparison. The ADR introduces a specific numeric range for Electron binary size that the essay does not support. This is a minor overclaim — the directional argument (Electron is larger than Tauri) is well-established in the ecosystem, but the specific 150-210MB figure is unsourced and should not appear in an architectural decision record without a citation.
- **Recommendation:** Replace with the sourced claim from the essay ("significantly smaller binaries than Electron") or source the 150-210MB figure explicitly. The argument for choosing Tauri does not depend on the exact number — the unsourced specificity weakens the record.

---

**Issue 2.2**

- **Location:** ADR-003, Context section
- **Claim:** "Product discovery established that most Quercus users — community theater volunteers, school tech crews, first-time operators — have never used QLab." The section references "assumption inversion" and "the emergency operator stakeholder" as evidence sources.
- **Evidence gap:** Neither "product discovery" nor "the emergency operator stakeholder" appears as a named source in the research essay. The essay focuses on technical landscape research. There is no user research, persona document, interview, or usage survey cited or summarized anywhere in the evidence trail that validates the claim that "most" users have never used QLab. The plain language decision is likely correct directionally — the essay does establish that QLab is macOS-only and the target audience includes Windows and Linux users — but the claim about what "most" users have or haven't used requires its own evidence. The ADR presents user research conclusions that do not exist in the evidence trail.
- **Recommendation:** Either reference the actual source of "product discovery" (if a separate document exists) or reframe the argument on what the essay does support: "The target audience includes Windows and Linux users for whom QLab is inaccessible, and therefore many will have no QLab background. Plain language reduces the learning curve for this audience." Remove or qualify the "most users" claim until user research is documented.

---

**Issue 2.3**

- **Location:** ADR-004, Context section; decision body
- **Claim:** The show file format decision (directory bundle vs. single archive) is presented as a choice between two evaluated options, with the directory bundle chosen. The comparison cites macOS conventions (`.app` bundles, Logic Pro `.logicx`).
- **Evidence gap:** The research essay does not evaluate show file formats at all. The essay states only that a "self-contained save format" is an operator requirement and defers the specifics. ADR-004 thus rests entirely on internal reasoning rather than on research evidence — which is legitimate, but the ADR does not acknowledge this. More substantively, the decision introduces a dual-format strategy (working directory + `.quercus.zip` transport format) that is not derived from any stated requirement or research finding. The essay does not mention zip archives or transport formats. This is a design elaboration introduced in the ADR without a backing requirement or evaluated tradeoff.
- **Recommendation:** The directory bundle choice is well-reasoned internally, but the ADR should acknowledge that this is an engineering judgment call, not a research-backed finding. The `.quercus.zip` transport format should be flagged as an elaboration beyond the minimum requirement and deferred explicitly: "The zip export path is additive; the MVP need only implement the directory format." Without this framing, the dual-format commitment creates unneeded scope.

---

**Issue 2.4**

- **Location:** ADR-005, Decision section — "In order" group behavior
- **Claim:** "Each GO (or Then chain) advances to the next child [in an 'in order' group]. The group completes when the last child finishes."
- **Evidence gap:** This creates a subtle but significant interaction with domain model invariant #1: "GO is unconditional. GO always fires the on-deck cue and advances the playhead." When the playhead is inside an "in order" group, pressing GO should advance within the group — but invariant #1 speaks of the playhead as a single entity advancing through the cue list. The domain model's Relationships section states "Cue List has one Playhead," implying a single playhead. ADR-005 implicitly requires the playhead to be scoped to the current container (group or top-level list) when inside a group, but does not make this explicit. The term "playhead" in the domain model is defined against the cue list, not against a group. This terminological gap between ADR-005's model (scoped GO advancement) and the domain model's single-playhead invariant is unresolved.
- **Recommendation:** ADR-005 should explicitly state how the playhead model extends to groups: whether there is a single playhead with a stack of group contexts, multiple playheads, or a different mechanism. This is not a fatal flaw in the decision — the behavior described is sensible — but the interaction with invariant #1 needs to be made explicit rather than left implicit. The domain model open question about Then/group interaction was the trigger for this ADR; the ADR resolves the behavioral question but does not resolve the model-level tension with the single-playhead invariant.

---

**Issue 2.5**

- **Location:** ADR-006, Context section
- **Claim:** "Bluetooth A2DP supports only one reliable audio stream per physical adapter. Multiple USB dongles work on Linux/macOS but not reliably on Windows."
- **Evidence gap:** The essay supports both of these claims. However, ADR-006's decision introduces the concept of `latency_offset_ms` as a per-device field in the `SpeakerOutput` trait. The essay mentions latency compensation ("each speaker carries a per-device latency offset for compensation") but presents it as a design implication, not a researched or validated mechanism. No source confirms that fire-early compensation adequately handles Bluetooth jitter (±100-200ms per the essay) or Snapcast's buffer latency at the cue-level timing granularity that theater requires. The essay itself notes that Bluetooth latency involves "significant jitter (±100-200ms)" — fixed offset compensation does not address jitter, only mean latency. The ADR does not surface this limitation.
- **Recommendation:** Add a consequence noting that `latency_offset_ms` compensates for fixed latency but does not address jitter. For Bluetooth or high-jitter outputs, tight cue synchronization cannot be guaranteed by this mechanism alone. This is important context for users who might believe the offset field solves multi-device sync completely.

---

### P3 — Consider

---

**Issue 3.1**

- **Location:** ADR-002, Context section
- **Claim:** "Web Audio API in Tauri's webview was measured at 30-80ms latency on Windows."
- **Evidence gap:** The essay describes this figure as "community benchmarks" without naming the source. ADR-002 presents it as a measured fact ("was measured at") without the qualifier. The essay's framing ("community benchmarks report") appropriately signals the evidential weight; the ADR's framing does not. This is a minor rhetorical tightening issue, not a logical error — the directional conclusion (Web Audio latency exceeds the threshold) is well-supported by the essay's reasoning even if the exact figures are approximate.
- **Recommendation:** Change "was measured at" to "community benchmarks report" (matching the essay's framing) or add "(community benchmarks)" after the figure to preserve the evidential status.

---

**Issue 3.2**

- **Location:** ADR-002, Consequences (Positive) — "Pure Rust stack — no FFmpeg, no C library dependencies, simplified cross-compilation"
- **Claim:** The essay notes Symphonia's performance is "generally comparable to FFmpeg for common codecs on typical hardware (benchmarks range from 0.45x to 1.51x depending on codec and architecture)." ADR-002 lists "Pure Rust stack" as an unqualified positive without acknowledging that the 0.45x lower bound represents Symphonia decoding at less than half FFmpeg's throughput in some codec/architecture combinations.
- **Evidence gap:** For typical theater audio (WAV, FLAC, MP3 at moderate bit rates), decoding speed is not a constraint — no practical problem arises from a 0.45x codec throughput figure at theater-scale file sizes. But the ADR presents the pure-Rust choice as purely positive without noting this tradeoff. The essay acknowledges the range explicitly; the ADR does not.
- **Recommendation:** The omission is unlikely to matter in practice for theater use. If desired for completeness, add a note: "Symphonia's decoding throughput is generally comparable to FFmpeg; performance at theater-scale file sizes is not a constraint." This surfaces the tradeoff the essay documents without overstating the risk.

---

**Issue 3.3**

- **Location:** ADR-003, Consequences (Neutral) — "The domain model and codebase use the Quercus vocabulary exclusively. QLab terms do not appear in type names, variable names, or internal documentation."
- **Claim:** This is listed as a consequence of the vocabulary decision, implying it follows from ADR-003.
- **Evidence gap:** This is actually a constraint the ADR is imposing on the codebase, not a consequence that follows from the decision. The domain model's open question explicitly notes the tension: "Professional users migrating from QLab expect 'pre-wait' and 'auto-follow.' Quercus uses 'delay' and 'then.'" ADR-003 resolves the UI vocabulary question but lists an internal codebase naming constraint as a neutral consequence without explaining the reasoning. If a developer must not use QLab terms in variable names, that is a rule requiring justification (likely: avoid cognitive mismatch between codebase internals and documentation). The rule is reasonable but should be stated as a decision with a rationale, not quietly embedded in a Consequences section.
- **Recommendation:** Either promote the codebase naming rule to its own Decision bullet with explicit rationale ("to prevent cognitive mismatch between internal code and user documentation") or move it to the domain model as a resolved question, since the domain model is the appropriate place for canonical vocabulary governance.

---

## Cross-Document Consistency Notes

These are not issues but observations that should be tracked:

**Then terminology gap between domain model and ADR-003.** The domain model defines "Then" as a behavior with four variants: *wait for GO*, *play next*, *play next when this ends*, *play next after [duration]*. ADR-003's vocabulary table maps these to QLab equivalents. The mapping is consistent. However, the domain model's open question — "Can both QLab vocabulary and plain language coexist?" — remains open and is not addressed by ADR-003, which resolves only the primary UI label question, not the documentation/tooltip cross-reference strategy.

**ADR-005 resolves the domain model's open question about Then/group interaction.** The domain model explicitly lists "How does the 'Then' model interact with Cue Groups?" as an open question. ADR-005 answers it. The domain model's Amendment Log should be updated to reflect this resolution.

**Speaker Output domain concept.** The domain model defines "Speaker Output" as a future concept with the note "MVP uses the system default output." ADR-006 establishes the `SpeakerOutput` trait from the start (not deferred to a later phase). This is consistent — ADR-006 explicitly distinguishes between the trait boundary (established now) and multi-output functionality (deferred). The domain model concept description is accurate and does not conflict.
