# Argument Audit Report

**Audited documents:** ADR-007 (React as Frontend Framework), ADR-008 (Component-Driven UI Development with Storybook and Playwright)
**Evidence trail:** Essay §001 (Theater Sound Cueing Landscape), Product Discovery, System Design, ADR-001, ADR-002
**Date:** 2026-03-23

---

## Summary

- **Argument chains mapped:** 11
- **Issues found:** 8 (0 P1, 5 P2, 3 P3)

### Chains Mapped

1. Essay defers framework choice → ADR-001 defers framework choice → ADR-007 resolves it (valid handoff)
2. 30Hz state updates → virtual DOM overhead risk acknowledged → memoization mitigation proposed (ADR-007)
3. User React experience → reduced friction → especially important under AI-assisted development (ADR-007)
4. Largest ecosystem → best drag-and-drop libraries → dnd-kit cited (ADR-007)
5. React-first Storybook origin → best-supported framework in Storybook → Storybook selected (ADR-007 → ADR-008)
6. AI cannot verify rendered output → feedback gap → Storybook stories as shared contract (ADR-008)
7. Emergency operator UX bar → visual hierarchy required → Storybook + axe-core enforces it (ADR-008)
8. Tech rehearsal = peak stress → deliberate visual hierarchy required → Storybook isolation supports it (ADR-008)
9. Screenshot tests → regressions caught automatically after human approval (ADR-008)
10. axe-core → WCAG 2.1 AA accessibility → supports emergency operator scenario (ADR-008)
11. Webview rendering differs across OS → cross-platform visual parity is not a goal (ADR-008, consistent with ADR-001)

---

## Issues

### P1 — Must Fix

No P1 issues found. No conclusion fails to follow from its evidence, and no claim directly contradicts the accepted ADR set.

---

### P2 — Should Fix

**Issue 1: React ecosystem claim is asserted, not scoped**

- **Location:** ADR-007, Consequences — Positive, bullet 1
- **Claim:** "Largest ecosystem for drag-and-drop libraries (dnd-kit), component patterns, and community support"
- **Evidence gap:** The essay and product discovery do not compare frontend ecosystems. The claim that React has the "largest" drag-and-drop ecosystem is asserted without any comparison to Vue or SolidJS equivalents (e.g., Vue Draggable, Solid DnD). The claim may be accurate — React's ecosystem is very large — but no evidence in the trail supports it as a measured comparison. The ADR identifies drag-and-drop as a requirement derived from the designer workflow (product discovery), but it does not show that this requirement tips the scales toward React specifically.
- **Recommendation:** Soften to "mature ecosystem with well-maintained drag-and-drop libraries (dnd-kit)." If the comparison is important to the decision, note that Vue and SolidJS have comparable options and briefly state why React's was preferred (familiarity, maintenance cadence, or another concrete factor).

---

**Issue 2: "Storybook was built for React originally" does not support "best-supported"**

- **Location:** ADR-007, Consequences — Positive, bullet 2; ADR-008 presupposes this
- **Claim:** "Best-supported framework in Storybook (ADR-008) — Storybook was built for React originally"
- **Evidence gap:** This is a genetic argument: Storybook's React origin is offered as evidence that React is better-supported in Storybook today. The logical step is unstated: "built for React first" does not entail "still best for React." Storybook has first-class support for Vue, Svelte, and SolidJS as of recent versions. The claim may be true, but the reasoning offered does not establish it. It also creates a circular dependency with ADR-008: ADR-007 cites Storybook as a reason to pick React, and ADR-008 cites React as a reason to pick Storybook, without either document establishing an independent justification for the coupling.
- **Recommendation:** State the actual support advantage concretely (e.g., more community story examples, more addons targeting React, faster version compatibility), or acknowledge that Storybook is effectively framework-neutral today and that the React choice is made on other grounds. Break the circular framing.

---

**Issue 3: "User's existing React experience" — hidden scope of this rationale**

- **Location:** ADR-007, Context (final sentence) and Consequences — Positive, bullet 4
- **Claim:** "User's existing React experience reduces frontend debugging friction — critical when AI-assisted development cannot visually verify output"
- **Evidence gap:** This rationale is sound and honest, but it carries an unstated assumption: that the user's experience advantage outweighs any technical advantages another framework might offer for the specific requirements (particularly 30Hz rendering, where Svelte and SolidJS have measurable advantages). The ADR acknowledges virtual DOM overhead as a negative but dismisses it as "manageable with memoization." This dismissal is unsubstantiated — no evidence in the trail benchmarks React at 30Hz in a Tauri webview, or confirms that memoization is sufficient at that frequency for a list of 10+ active cues with per-cue progress bars. The ADR-002 risk note explicitly flags the 30Hz IPC assumption as unvalidated. The choice of React adds a second unvalidated assumption layered on top of that.
- **Recommendation:** Acknowledge this explicitly: "The 30Hz rendering assumption at the React layer is also unvalidated. The spike that validates Tauri Channel throughput (ADR-002 risk) should include a React rendering test — if memoization proves insufficient, SolidJS's fine-grained reactivity is the fallback." This turns a hidden assumption into a tracked risk.

---

**Issue 4: ADR-008 does not address the cross-platform screenshot test problem it raises**

- **Location:** ADR-008, Consequences — Neutral, final bullet
- **Claim:** "Playwright screenshots are platform-specific (webview rendering differs across OS). Cross-platform visual parity is not a goal — usability and correctness on each platform are."
- **Evidence gap:** The ADR acknowledges that screenshots are platform-specific but does not resolve how baseline management will work across three platforms. If baselines are captured on macOS and CI runs on Linux, screenshot tests will fail on rendering differences that are not regressions. The ADR declares that "cross-platform visual parity is not a goal" but does not specify on which platform baselines will be established, whether CI will run Playwright on all three platforms, or how a rendering difference (a real non-regression) will be distinguished from an actual visual regression. This is not a minor footnote — it directly determines whether the screenshot test strategy is executable or aspirational.
- **Recommendation:** Add a decision: specify the platform on which baselines will be established (likely macOS, since that is the primary development machine), acknowledge that CI screenshot tests will run only on that platform, and note that manual spot-checks on Windows/Linux serve as the cross-platform visual correctness check. Without this, the screenshot test strategy is underspecified.

---

**Issue 5: axe-core accessibility claim is stronger than the emergency operator evidence supports**

- **Location:** ADR-008, Consequences — Positive, bullet 3
- **Claim:** "axe-core enforces accessibility programmatically (contrast, ARIA, focus order), supporting the emergency operator UX bar without relying on manual inspection"
- **Evidence gap:** The emergency operator UX bar from the product discovery is "usable without training" — specifically: see a big GO button, read a cue note, press GO, trust the result. This is a cognitive usability requirement, not primarily a WCAG accessibility requirement. axe-core catches technical accessibility failures (contrast ratios, missing ARIA labels, broken focus order), but it does not verify cognitive simplicity, label clarity, or visual hierarchy prominence. The ADR implies that axe-core "supports" the emergency operator bar, but the evidence does not establish that WCAG 2.1 AA compliance maps to "understandable without training." These are related but distinct standards.
- **Recommendation:** Soften the claim: "axe-core enforces technical accessibility (contrast, ARIA, focus order) as a floor condition. Cognitive simplicity for the emergency operator — visual prominence of GO, clarity of cue notes — requires human review in Storybook." This preserves the value of axe-core without overclaiming its scope.

---

### P3 — Consider

**Issue 6: The React "no server components" note is technically accurate but potentially misleading**

- **Location:** ADR-007, Consequences — Neutral
- **Claim:** "React server components are irrelevant in Tauri's context (no server). Standard client-side React applies."
- **Evidence gap:** This is correct, but it creates a minor clarity risk. The statement could be read as implying that React's full feature set applies cleanly in a Tauri webview. In practice, some React ecosystem libraries assume a browser DOM (event model, clipboard API, file API) and behave differently in a webview context. The distinction between "no server" and "Tauri webview instead of a full browser" is relevant to library selection and is not flagged. This is a minor scope issue — it will not cause an architecture problem, but it may surface as a surprise during implementation.
- **Recommendation:** Optionally add a neutral note: "Some React ecosystem libraries assume full browser APIs not available in a webview (clipboard, file picker, certain drag events). Tauri provides native alternatives via commands — verify library compatibility before adding dependencies."

---

**Issue 7: ADR-008 story maintenance overhead is acknowledged but not scoped**

- **Location:** ADR-008, Consequences — Negative, bullet 1
- **Claim:** "Story maintenance overhead — each component needs stories kept in sync with its props and states"
- **Evidence gap:** The ADR acknowledges overhead but does not scope it against the MVP component count or the team size (one developer, AI-assisted). For a solo developer at MVP scale, story maintenance for every component may impose a cost that rivals the benefit — particularly for internal components not visible to the emergency operator or operator stakeholder. The ADR does not distinguish between "components that serve documented stakeholder UX bars" (GO button, cue note, active cue dashboard) and internal utility components where story overhead may not be justified. This is a prioritization gap, not a logical error.
- **Recommendation:** Add a note distinguishing coverage priority: "Stories are mandatory for all components that serve the three UX bars (emergency operator, operator glanceability, designer tech-rehearsal flow). Internal or utility components may ship without stories where the risk of visual regression is low."

---

**Issue 8: The interaction between the 30Hz channel and React's render batching is not addressed**

- **Location:** ADR-007 Consequences — Negative, bullet 1; ADR-008 (implicitly, since components must render this state); also relevant to System Design §IPC Bridge
- **Claim:** ADR-007 acknowledges virtual DOM overhead at 30Hz and proposes memoization. ADR-008 describes Storybook stories as verifying component states. Neither document addresses how Storybook stories will cover the 30Hz streaming scenario — stories show static states, not continuous update streams.
- **Evidence gap:** This is a gap at the intersection of both ADRs: the primary runtime challenge (continuous 30Hz state updates) is neither testable in Storybook stories nor covered by the memoization recommendation beyond a general pointer. There is no explicit plan for verifying that the active cue dashboard renders correctly under sustained 30Hz updates — this is the one case where the AI-development feedback gap (the motivation for ADR-008) is most acute, and it is the case that Storybook stories cannot cover by design.
- **Recommendation:** Acknowledge this explicitly in either ADR-007 or ADR-008: "Storybook stories verify static component states. The 30Hz streaming scenario — sustained updates to the active cue dashboard — requires a separate integration test or manual verification during the IPC spike (ADR-002). Stories do not substitute for this."
