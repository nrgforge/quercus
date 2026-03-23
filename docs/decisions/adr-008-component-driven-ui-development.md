# ADR-008: Component-Driven UI Development with Storybook and Playwright

**Status:** Accepted

## Context

The frontend serves three stakeholders with different visual needs: the emergency operator (one large GO button, one cue note — usable without training), the sound operator (glanceable status of active cues and on-deck cue), and the sound designer (full cue property editing under tech rehearsal's time pressure). These requirements demand deliberate visual hierarchy, not incidentally correct layout.

AI-assisted development introduces an additional constraint: the AI cannot visually verify rendered output. This creates a feedback loop gap that does not exist with backend code, where tests verify behavior programmatically. Without a structured approach, visual regressions accumulate silently and page-level UI development becomes fragile.

The product discovery identifies tech rehearsal as the peak stress moment where UX smoothness matters most. The emergency operator scenario sets a UX bar: the interface must be understandable without training. Both require visual hierarchy that is designed and maintained through an explicit workflow.

## Decision

Develop all frontend components in isolation using Storybook. Each component has stories covering its meaningful visual states. Visual correctness is baselined through Playwright screenshot tests against Storybook stories. Accessibility is verified via the axe-core Storybook addon.

The development workflow:
1. Define component states as Storybook stories — these are the shared contract between AI-generated code and human visual review
2. Human verifies visual correctness in Storybook's isolated view
3. Playwright captures screenshot baselines of approved stories
4. Subsequent code changes are regression-tested against baselines automatically
5. axe-core runs on every story to enforce accessibility (WCAG 2.1 AA)

All tools are free and open source: Storybook (MIT), Playwright (Apache 2.0), axe-core (MPL 2.0).

## Consequences

**Positive:**
- Stories enumerate component states explicitly — the AI reasons about props and state, the human verifies visuals. This creates shared language across the feedback gap.
- Screenshot baselines catch visual regressions automatically after initial human approval — the human reviews once, automation guards it after that
- axe-core enforces technical accessibility (contrast, ARIA, focus order) as a floor condition. Cognitive simplicity for the emergency operator — visual prominence of GO, clarity of cue notes — requires human review in Storybook. axe-core catches what automation can; the emergency operator UX bar also demands human judgment about visual hierarchy.
- Components developed in isolation are inherently more testable and reusable
- Storybook's controls panel allows interactive exploration of component variations during development

**Negative:**
- Story maintenance overhead — each component needs stories kept in sync with its props and states. Stories are mandatory for components that serve the three UX bars (emergency operator, operator glanceability, designer tech-rehearsal flow). Internal or utility components may ship without stories where the risk of visual regression is low.
- Screenshot tests are sensitive to intentional design changes (all baselines need updating). Manageable with focused per-component screenshots rather than full-page captures.
- Storybook adds a build-time dependency and configuration surface

**Neutral:**
- Storybook does not solve layout composition — how components arrange on a page still requires human review. It solves component-level correctness, not page-level design.
- Playwright screenshots are platform-specific (webview rendering differs across OS). Baselines are established on the primary development platform (macOS). CI screenshot tests run against macOS baselines only. Cross-platform visual correctness is verified via manual spot-checks on Windows and Linux — automated visual regression is per-platform, not cross-platform.
- Storybook stories verify static component states. The 30Hz streaming scenario — sustained updates to the active cue dashboard — requires a separate integration test or manual verification during the IPC spike (ADR-002). Stories do not substitute for continuous-update testing.
