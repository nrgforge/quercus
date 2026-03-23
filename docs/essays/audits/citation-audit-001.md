# Citation Audit Report

**Audited document:** `/Users/nathangreen/Development/quercus/docs/essays/001-theater-sound-cueing-landscape.md`
**Evidence trail:** `/Users/nathangreen/Development/quercus/docs/essays/research-logs/research-log.md`
**Date:** 2026-03-23

---

## Summary

- **Total references checked:** 28
- **Verified:** 22
- **Issues found:** 6

References checked cover: QLab pricing and free-tier behavior, Figure 53 attribution, Linux Show Player version and star count, LivePlay details (creation date, commit count, stars, license, tech stack), Show Cue System pricing, MultiPlay status, SoundShow pricing, ShowQ last-commit date, kira version and release date, Symphonia performance claim vs. FFmpeg, CPAL platform backends, Bluetooth A2DP latency and jitter figures, Snapcast protocol and latency, Raspberry Pi pricing, and Tauri IPC latency figure.

---

## Issues

### P1 — Must Fix

#### Issue 1: QLab audio license price stated as $399; current price is $499

- **Location:** "The Problem: QLab's Shadow" section, paragraph 1
- **Claim:** "Its audio license costs $399; a full bundle approaches $999."
- **Finding:** QLab 5 was released in 2022. Multiple secondary sources report the single audio license price as $499, not $399. The $399 figure matches historical QLab 4 pricing. The direct shop page at `qlab.app/shop` did not render pricing content via fetch, but a corroborating search result states "QLab 5 was released in 2022 with a single license cost of $499." The $399 figure is likely carried over from QLab 4 and is stale. The bundle price ("approaches $999") could not be independently confirmed or denied and may also be outdated.
- **Recommendation:** Verify current prices directly at `https://qlab.app/shop/` and update both figures. If QLab 4 pricing was intentionally cited as a historical reference point, that context must be made explicit.

---

#### Issue 2: SoundShow Pro price stated as "EUR 35"; current price is EUR 45

- **Location:** "The Open-Source Landscape" section, paragraph listing SoundShow
- **Claim:** "SoundShow offers cross-platform support at a low price point (free core, EUR 35 Pro)"
- **Finding:** The SoundShow Pro page at `soundshow.app/sound-show-pro` shows the Pro version at EUR 45.00, not EUR 35. The research log does not record a price for SoundShow, so there is no intermediate sourcing to trace this figure to. It appears to be a stale or incorrect price.
- **Recommendation:** Update to EUR 45.00, or note the price as approximate and subject to change with a link to the product page.

---

#### Issue 3: ShowQ described as "last commit 2015"; actual last commit was September 2020

- **Location:** "The Open-Source Landscape" section: "Several abandoned open-source projects exist — ShowQ (last commit 2015) ..."
- **Claim:** ShowQ's last commit was in 2015.
- **Finding:** A GitHub API query against `evandelisle/showq` returned a last commit date of 2020-09-07. The project is still abandoned — 58 commits total, 17 open issues, no recent activity — but the last commit was 2020, not 2015. The research log does not record when ShowQ was last updated.
- **Recommendation:** Correct to "last commit 2020." The characterization of the project as abandoned remains accurate and does not need to change.

---

### P2 — Should Fix

#### Issue 4: Symphonia performance claim uses a simplified "+/-15%" figure that misrepresents the benchmark data

- **Location:** "The Rust Audio Stack" section: "Symphonia is a pure-Rust audio decoder... with performance within +/-15% of FFmpeg."
- **Claim:** Symphonia performance is within +/-15% of FFmpeg across the board.
- **Finding:** The Symphonia BENCHMARKS.md file states "Symphonia is very competitive against FFmpeg across a range of common processors and codecs" but the actual benchmark results range from 0.45x to 1.51x FFmpeg's speed depending on CPU architecture and codec — a much wider spread than "+/-15%" implies. The +/-15% figure appears in Symphonia's README as a general characterization, but the underlying data shows some codecs on some hardware perform significantly worse. The research log reproduces this figure verbatim ("Performance within ±15% of FFmpeg") without noting the variance.
- **Recommendation:** The "+/-15%" figure is the project's own stated characterization and appears in their README, so citing it is defensible. However, adding a qualifier — e.g., "within +/-15% of FFmpeg for most codecs on typical hardware" — would be more accurate and less likely to mislead if the application encounters a codec/architecture combination in the tail of the distribution.

---

#### Issue 5: Tauri IPC invoke latency figure of "~0.5ms" is derived from a third-party benchmark, not official documentation

- **Location:** "Tauri Integration" section: "The frontend sends commands (play, stop, fade) via Tauri's IPC invoke mechanism (~0.5ms latency)."
- **Claim:** Tauri IPC invoke latency is approximately 0.5ms.
- **Finding:** The 0.5ms figure comes from an independent benchmark site (`state-sync` benchmarks) that tested small payloads under specific conditions. It is not stated in Tauri's official documentation. A separate community discussion notes that latency for 10MB of data is ~5ms on macOS and ~200ms on Windows, illustrating that latency is payload-dependent. For the small command payloads described in the essay (play/stop/fade commands), 0.5ms is a plausible estimate, but the figure lacks an authoritative source and may not hold on Windows under all conditions. The research log cites this figure without noting its provenance.
- **Recommendation:** Add a qualifier such as "~0.5ms latency for small command payloads on macOS, potentially higher on Windows" or link to the benchmark source. The claim is directionally correct and the distinction matters for a cross-platform application.

---

### P3 — Consider

#### Issue 6: Snapcast latency described as "sub-20ms" in the essay; Snapcast documentation claims sub-0.2ms inter-client deviation

- **Location:** "Multi-Speaker Routing" section: "Raspberry Pi nodes (~$15 each) act as network audio endpoints with sub-20ms latency and near-zero jitter."
- **Claim:** Snapcast achieves sub-20ms latency.
- **Finding:** Snapcast's GitHub documentation states "Typically the deviation is below 0.2ms" — but this refers to inter-client synchronization deviation, not end-to-end latency from audio source to speaker output. The actual end-to-end latency is configurable via buffer size and is typically in the range of tens to hundreds of milliseconds depending on buffer settings. The essay's "sub-20ms latency" claim conflates synchronization precision with end-to-end delivery latency. The research log states "Sync within ~5ms, near-zero jitter," which similarly conflates these two properties. The research log also uses "sub-20ms latency" without a specific citation.
- **Recommendation:** Clarify that Snapcast achieves very tight inter-speaker synchronization (sub-millisecond deviation between clients) while end-to-end latency is configurable and typically 20-100ms depending on buffer settings. The current wording could mislead a reader into thinking Snapcast delivers audio with less than 20ms of total latency, which is not generally true. For site-specific theater where synchronization between speakers matters more than absolute latency, Snapcast's synchronization properties are the more relevant metric and should be foregrounded.

Note: The Raspberry Pi "~$15 each" price in the same sentence is accurate for the Raspberry Pi Zero 2 W as of 2025-2026.

---

## Verified Claims

The following claims were checked and found to be accurate or sufficiently supported:

1. QLab is developed by Figure 53. (Verified.)
2. QLab runs exclusively on macOS. (Verified.)
3. A free tier exists with stereo-only playback and no multi-output routing. (Verified via QLab documentation and forum sources.)
4. Linux Show Player is built in Python with GStreamer and PyQt. (Verified.)
5. Linux Show Player is GPL-3.0 licensed. (Verified.)
6. Linux Show Player version 0.6.5, April 2025. (Verified via GitHub releases page.)
7. Linux Show Player has 284 GitHub stars. (Verified via GitHub.)
8. Linux Show Player is Linux-only. (Verified.)
9. LivePlay created October 2025. (Verified: October 31, 2025 per GitHub.)
10. LivePlay is AGPL-3.0 licensed. (Verified.)
11. LivePlay is built with Electron, Vue 3, and Howler.js. (Verified via GitHub.)
12. LivePlay has 43 commits and 13 stars. (Verified via GitHub.)
13. LivePlay is cross-platform (Windows, macOS, Linux). (Verified.)
14. Show Cue System (SCS) pricing range of $62-$268. (Verified: Lite at $62, Platinum at $268.)
15. SCS is Windows-only and proprietary. (Verified.)
16. MultiPlay is Windows-only, freeware, single developer. (Verified.)
17. kira version 0.12.0, released February 2026. (Verified: February 18, 2026.)
18. kira has 50+ releases. (Verified: 50 total versions per crates.io.)
19. kira uses CPAL for audio I/O and Symphonia for decoding. (Verified via crates.io dependency graph.)
20. CPAL abstracts WASAPI on Windows, CoreAudio on macOS, ALSA/JACK/PipeWire on Linux. (Verified.)
21. CPAL achieves sub-5ms latency with ASIO or JACK backends. (Consistent with CPAL documentation and community sources; no contradicting evidence found.)
22. Snapcast exposes a JSON-RPC WebSocket API. (Verified via Snapcast documentation.)
