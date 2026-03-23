# Argument Audit Report

**Audited document:** `/Users/nathangreen/Development/quercus/docs/essays/001-theater-sound-cueing-landscape.md`
**Evidence trail:** `/Users/nathangreen/Development/quercus/docs/essays/research-logs/research-log.md`
**Date:** 2026-03-23

---

## Summary

- **Argument chains mapped:** 5
- **Issues found:** 11 (1 P1, 6 P2, 4 P3)

### Argument chains

1. QLab defines the feature floor → that floor is documentable → Quercus should target it
2. The open-source landscape has a structural gap → no single tool covers the required combination → the gap is confirmed by forum evidence
3. Web Audio (in Tauri's webview) is not viable for theater → Rust audio is the correct layer
4. kira is the best audio engine for the stated requirements
5. Bluetooth multi-speaker is not viable for tight cueing → Snapcast is the better alternative → a trait-based output abstraction is the correct architectural response

---

## Issues

### P1 — Must Fix

---

**Issue 1.1**

- **Location:** "The Structural Gap" section (essay); cross-reference with research log Q2 "structural gap" list
- **Claim:** The essay lists the structural gap as: cross-platform support, open-source licensing, a sequential cueing model, timing orchestration, reliable low-latency audio playback, and a UI accessible to non-technical operators.
- **Evidence gap:** The research log's structural gap list (Q2, "The structural gap") includes two items that the essay omits: *reliable multi-output audio routing* and *MIDI/OSC control*. The research log presents these as part of the gap's definition. The essay's version of the same list quietly drops them — without explaining that they have been reclassified as deferred features. This creates a logical inconsistency: the gap as defined in the evidence trail is broader than the gap the essay claims to close, yet the essay presents its scope as sufficient to address the gap. A reader of the essay alone will not know the definition has been narrowed.
- **Recommendation:** Either (a) quote the research log's six-item gap faithfully and then explicitly state that multi-output routing and MIDI/OSC are deferred — and acknowledge this means the MVP does not fully close the gap — or (b) revise the framing from "closes the structural gap" to "closes the most critical subset of the gap." The current wording implies the MVP delivers what the gap demands, but it does not deliver multi-output routing or MIDI/OSC, which are on the research log's gap list.

---

### P2 — Should Fix

---

**Issue 2.1**

- **Location:** "Why Not Web Audio?" section
- **Claim:** "Web Audio in a desktop webview introduces 30-80ms trigger-to-sound latency on Windows."
- **Evidence gap:** The research log (Q3, audio stack) states "30-80ms latency in Tauri's webview on Windows" as a finding, but attributes this to the Web Audio API in that context — without citing a specific source, benchmark, or test methodology. The essay elevates this figure to a confident assertion. The latency figure is plausible and consistent with known WebView2 buffering behavior, but it is presented as a measured fact when the research log treats it as a research finding without a primary citation. More importantly, the essay says "30-80ms" is not acceptable for a theater operator who expects "zero perceptible delay," but does not define the perceptual threshold at which latency becomes noticeable. The human auditory system's just-noticeable delay for sound is approximately 20-30ms in controlled conditions — making 30ms borderline rather than clearly unacceptable.
- **Recommendation:** Qualify the latency claim with its source basis ("consistent with reported WebView2 audio buffering behavior") and add a brief note on the perceptual threshold to make the "not acceptable" judgment legible. Alternatively, tighten the latency range to the higher end (50-80ms) where it is clearly above threshold, or cite a concrete comparison: the Rust stack achieves sub-15ms in standard mode, which is below the typical 20-30ms auditory threshold.

---

**Issue 2.2**

- **Location:** "The Rust Audio Stack" — CPAL subsection
- **Claim:** "CPAL achieves sub-5ms latency with ASIO or JACK backends, and sub-15ms in standard mode."
- **Evidence gap:** The research log (Q3) states "Achievable latency: <5ms with ASIO/JACK, ~10ms in standard mode." The essay changes "~10ms" to "sub-15ms." These are not the same claim: the research log's "~10ms" is a point estimate; the essay's "sub-15ms" is an upper bound. The upper-bound form is more conservative and technically safer, but the inconsistency between the essay and its own evidence trail is a traceability problem. If a reader checks the research log, they will see a different number. This could undermine confidence in the document's fidelity to its evidence.
- **Recommendation:** Align the essay's latency figure with the research log ("approximately 10ms in standard mode") or explain the basis for broadening the estimate to sub-15ms (e.g., adding headroom for platform variance).

---

**Issue 2.3**

- **Location:** "The Open-Source Landscape" — LivePlay subsection
- **Claim:** "Its Howler.js audio engine uses HTML5 Audio elements rather than the Web Audio API, which precludes access to precise timing, real-time metering, and multi-output routing."
- **Evidence gap:** The research log (Q3, LivePlay analysis) specifies that this limitation arises from `html5: true` on all Howler instances. The research log also notes that switching to Web Audio mode is "a deep change" — implying it is possible, not impossible. The essay's phrasing ("precludes access") implies a permanent architectural limitation rather than a current configuration choice that could in principle be changed. This overstates the constraint.
- **Recommendation:** Soften to: "Its current configuration uses HTML5 Audio elements rather than the Web Audio API, which in its present form precludes access to precise timing, real-time metering, and multi-output routing. Switching would require deep architectural changes." This preserves the conclusion while accurately representing the nature of the constraint.

---

**Issue 2.4**

- **Location:** "The Open-Source Landscape" — LivePlay subsection; and "The Approach" section
- **Claim:** The essay concludes that building Quercus from scratch on a Rust/Tauri stack is the right approach, rather than forking or extending LivePlay.
- **Evidence gap:** The research log (Q3, LivePlay analysis) raises this question explicitly — "at that point, the question becomes whether the Electron/Howler.js foundation is the right starting point vs. building on a more capable audio stack" — but does not resolve it as a formal decision with stated criteria. The essay adopts the "build fresh" conclusion without making the decision criteria explicit. The implicit criteria appear to be: (a) LivePlay's audio architecture cannot support theater requirements without a near-total rewrite; (b) the Electron/Howler.js stack imposes performance ceilings the Rust stack does not. Both are reasonable, but neither is stated as a premise. A reader cannot reconstruct why "fork LivePlay" was rejected without those premises.
- **Recommendation:** Add a brief paragraph in "The Approach" section — or a sentence in the LivePlay analysis — that states the decision criteria explicitly: "The required changes to LivePlay's audio engine (replacing html5:true Howler with Web Audio, adding a clock-driven scheduler, building a cue-pointer model) constitute a near-total rewrite of the playback layer. At that point, the Electron overhead and the Web Audio ceiling on multi-output routing make the Rust/Tauri stack preferable."

---

**Issue 2.5**

- **Location:** "Multi-Speaker Routing" section
- **Claim:** "Snapcast — an open-source WiFi-based synchronized audio system — is a more capable solution. Raspberry Pi nodes (~$15 each) act as network audio endpoints with sub-20ms latency and near-zero jitter."
- **Evidence gap:** The research log (Q4) states "Sync within ~5ms, near-zero jitter" for Snapcast. The essay changes this to "sub-20ms latency." These are meaningfully different figures: 5ms sync is a claim about synchronization across nodes, while "sub-20ms latency" is a claim about end-to-end trigger-to-sound delay. They measure different things. Neither the research log nor the essay clarifies which latency metric is being used (trigger-to-sound, synchronization across nodes, or total round-trip). For site-specific theater, synchronization latency between speakers is the relevant metric; absolute trigger-to-sound latency matters less if all speakers are equally delayed.
- **Recommendation:** Clarify the latency metric. The research log's "sync within ~5ms" appears to describe inter-node synchronization; cite that figure and specify what it measures. If the "sub-20ms" in the essay is a different claim (end-to-end trigger latency), provide its basis separately. The current discrepancy between the essay and its evidence trail is unexplained.

---

**Issue 2.6**

- **Location:** "Multi-Speaker Routing" section
- **Claim:** "multiple USB Bluetooth dongles (~$10 each) work around this on Linux (PipeWire) and macOS (CoreAudio)"
- **Evidence gap:** The research log (Q4) notes that on Windows, multi-dongle Bluetooth routing is "unreliable — Single Bluetooth stack conflicts with multiple adapters." The essay omits this Windows limitation entirely in this sentence, listing only Linux and macOS. A reader might conclude that the dongle workaround is viable on all three platforms. The omission is not corrected elsewhere in the section.
- **Recommendation:** Add "but not reliably on Windows, where Bluetooth stack conflicts between multiple adapters are documented" after "(CoreAudio)" — or consolidate with the subsequent paragraph's discussion of latency limitations so the Windows gap is visible.

---

### P3 — Consider

---

**Issue 3.1**

- **Location:** "What Operators Actually Need" — "The Essential Organizational Layer" subsection
- **Claim:** "The standing-by cue's notes are displayed prominently — this is how stage managers communicate instructions to the sound operator within the software itself."
- **Evidence gap:** The research log (Q1) documents cue coloring and notes as standard QLab features but does not describe the notes field as a stage manager communication channel. This specific use-case framing — notes as an inter-person communication medium — is an inference the essay draws without citing a source. It may be a real practice in some venues, but it is stated as a general fact.
- **Recommendation:** Qualify as "a common practice" or "one use" rather than stating it as the definitive function: "Operators often use the notes field to surface instructions from stage managers or production documents during a live show."

---

**Issue 3.2**

- **Location:** Abstract
- **Claim:** "The research confirms a well-documented gap in the open-source landscape — no existing project combines cross-platform support, open-source licensing, a proper sequential cueing model, and reliable audio performance."
- **Evidence gap:** The abstract's four-item list of the gap's components differs from both the essay body's six-item version (which adds "timing orchestration" and "UI accessible to non-technical operators") and the research log's six-item version (which includes "reliable multi-output audio routing" and "MIDI/OSC control"). Three different lists appear across the abstract, essay body, and research log for what is presented as the same gap. While the abstract is a compression, the varying enumerations could create reader confusion about what Quercus actually addresses.
- **Recommendation:** Align the abstract's list with the essay body's list (or a conscious subset of it), and add a parenthetical noting that the full gap also includes multi-output routing and MIDI/OSC, which are deferred.

---

**Issue 3.3**

- **Location:** "The Audio Engine Decision" — kira subsection
- **Claim:** "kira is a game audio library designed for precisely timed, layered audio. Its architecture aligns remarkably well with theater cueing requirements."
- **Evidence gap:** This is a sound conclusion well-supported by the research log. However, the research log (Q3, kira entry) notes one limitation the essay does not surface: "one AudioManager = one device (multi-output requires multiple managers)." The essay mentions kira's "sub-track mixer" as "the natural abstraction for future multi-output routing," but this is imprecise — kira's sub-tracks route within a single device's output channels, not to independent audio devices. True multi-device routing would require multiple `AudioManager` instances (one per device), which is an architectural complexity the essay's framing underplays.
- **Recommendation:** Add a clarifying sentence: "kira's sub-track mixer routes within a single output device. True multi-device routing — sending independent streams to separate audio hardware — would require one AudioManager instance per device, which the trait-based abstraction layer is designed to accommodate."

---

**Issue 3.4**

- **Location:** "The Open-Source Landscape" — abandoned projects list
- **Claim:** The essay lists "ShowQ (last commit 2015), Soundclip (never released), QPlayer (Windows-only)" as abandoned projects.
- **Evidence gap:** The research log (Q2, abandoned projects) includes "Open-Show-Cue (browser-based, proof-of-concept, March 2026)" in the abandoned list. The essay omits it. This is a minor omission — Open-Show-Cue is the least mature of the group — but it represents the most recent entry in the landscape, dated to the same month as the essay. Its omission could create the impression the landscape scan ended in 2025.
- **Recommendation:** Add Open-Show-Cue to the abandoned list with its description: "(browser-based, proof-of-concept, March 2026)" — this also demonstrates the scan's currency.

---

## Appendix: Argument Chain Map

| Chain | Premises | Conclusion | Assessment |
|-------|----------|------------|------------|
| 1. Feature floor | QLab is the de facto standard; its features are documented | The feature list in section 2 defines what Quercus must deliver | Sound. Inference is explicit and evidence is well-matched. |
| 2. Open-source gap | No existing tool satisfies all gap criteria simultaneously; forum evidence confirms demand | A new project is justified | Mostly sound, but the gap definition is inconsistently stated across abstract, body, and evidence trail (Issues 1.1, 3.2). |
| 3. Web Audio rejection | 30-80ms latency; no programmable multi-output; documented AudioWorklet glitching | Web Audio is not viable for theater | Sound, but the latency figure lacks a primary citation and the perceptual threshold is unstated (Issue 2.1). |
| 4. kira selection | Lock-free architecture; built-in tween system; sub-track mixer; active maintenance | kira is the correct audio engine | Sound. The kira-specific limitation (one AudioManager per device) is underplayed but does not invalidate the conclusion (Issue 3.3). |
| 5. Bluetooth / Snapcast | A2DP is point-to-point; Bluetooth adds 100-300ms latency with jitter; Snapcast achieves low sync latency | Trait-based abstraction is the correct architectural response | Sound as an architectural recommendation. Latency figures between essay and evidence trail are inconsistent and the Windows dongle limitation is omitted (Issues 2.5, 2.6). |
