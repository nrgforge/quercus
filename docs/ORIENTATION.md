# ORIENTATION.md

Navigation guide for anyone entering the Quercus project.

---

## What is this project?

Quercus is an open-source, cross-platform theater sound cueing application — a free alternative to QLab. It is built with Tauri v2 (Rust backend + webview frontend) and the kira audio engine. The primary audience is community theater volunteers and non-technical operators who need reliable, affordable sound control without QLab's macOS dependency or licensing costs.

---

## Where are the artifacts?

### Decisions
| File | Description |
|------|-------------|
| `decisions/adr-001-tauri-desktop-shell.md` | Tauri v2 as desktop shell |
| `decisions/adr-002-rust-audio-backend.md` | kira + Symphonia + CPAL audio stack |
| `decisions/adr-003-plain-language-vocabulary.md` | Plain language over QLab terminology |
| `decisions/adr-004-show-file-format.md` | .quercus directory bundle format |
| `decisions/adr-005-then-group-semantics.md` | Then behavior and cue group interaction |
| `decisions/adr-006-output-abstraction.md` | SpeakerOutput trait abstraction |
| `decisions/adr-007-react-frontend-framework.md` | React + TypeScript as frontend framework |
| `decisions/adr-008-component-driven-ui-development.md` | Storybook + Playwright + axe-core development workflow |

### Design Documents
| File | Description |
|------|-------------|
| `domain-model.md` | Domain vocabulary: 22 concepts, 13 actions, 9 invariants |
| `scenarios.md` | 44 behavior scenarios across 11 features |
| `system-design.md` | 6 modules, responsibility matrix, dependency graph, test architecture |
| `product-discovery.md` | Stakeholder map, jobs, mental models, value tensions, assumption inversions |
| `roadmap.md` | Work packages WP-A through WP-F with classified dependencies and transition states |

### Research
| File | Description |
|------|-------------|
| `essays/001-theater-sound-cueing-landscape.md` | Research essay: QLab features, open-source landscape, audio engine decision, Bluetooth routing |
| `essays/audits/citation-audit-001.md` | Citation verification of essay 001 |
| `essays/audits/argument-audit-001.md` | Argument audit of essay 001 |
| `essays/audits/argument-audit-decide-001.md` | Argument audit of ADRs 001–006 |
| `essays/audits/argument-audit-decide-002.md` | Argument audit of ADRs 007–008 |
| `essays/research-logs/001-theater-sound-cueing-landscape.md` | Research log for essay 001 |
| `essays/reflections/001-theater-sound-cueing-landscape.md` | Post-research reflections on essay 001 |

---

## What are the key decisions?

All eight ADRs are Accepted status.

- **ADR-001** — Use Tauri v2 as the desktop shell (cross-platform, Rust backend, webview UI)
- **ADR-002** — Use kira + Symphonia + CPAL as the audio stack (pure Rust, no native dependencies)
- **ADR-003** — Use plain language vocabulary instead of QLab terminology (operator-first design)
- **ADR-004** — Store show files as .quercus directory bundles (human-readable, asset-portable)
- **ADR-005** — Define Then-group semantics explicitly (sequential trigger behavior for cue groups)
- **ADR-006** — Abstract speaker output behind a SpeakerOutput trait (testable, swappable backends)
- **ADR-007** — Use React + TypeScript as the frontend framework (user familiarity, ecosystem maturity)
- **ADR-008** — Component-driven UI with Storybook, Playwright screenshots, axe-core (shared visual contract for AI-assisted development)

---

## What is the current state?

Architecture phase is complete. There is no source code yet — this is a greenfield project. All design documents, ADRs, scenarios, and the system design are finalized. The project is ready to enter the BUILD phase.

The roadmap defines six work packages. WP-A (Cue Model types) is the foundation and the correct place to start.

---

## What should I read first?

- **To understand the domain:** `domain-model.md` — the 9 invariants are the constitutional authority for all behavior decisions.
- **To understand the architecture:** `system-design.md` — modules, responsibilities, and dependency graph.
- **To understand why the decisions were made:** `essays/001-theater-sound-cueing-landscape.md`
- **To understand what to build next:** `roadmap.md`
