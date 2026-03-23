# ADR-004: Show File as a Directory Bundle

**Status:** Accepted

## Context

Invariant #4 requires show files to be self-contained: all referenced sounds must be bundled so a show file transferred to a different machine works without missing files. The sound library is per-show (domain model resolved question).

A show file must support: cue list data (cue properties, sections, groups, timing, notes), the sound library (curated but unplaced sounds), and all referenced audio files. It must be easy to copy to a USB drive, email, or share via cloud storage.

Two approaches were considered:
1. **Directory bundle** — a folder with a defined structure (data file + media subfolder). macOS apps commonly use this pattern (`.app` bundles, Logic Pro `.logicx`).
2. **Single archive file** — a ZIP or similar archive containing the same structure. Simpler to share as one file but requires pack/unpack.

## Decision

A show file is a directory with a `.quercus` extension containing:

```
my-show.quercus/
  show.json          # Cue lists, sections, cue properties, timing, notes
  sounds/            # All referenced audio files (copied on import)
  library/           # Sound library files (curated but unplaced)
```

A `.quercus.zip` export/import for easier sharing is a natural extension but is deferred to post-MVP. The working format is the directory.

Sound files are copied into the show file on import (not referenced by external path). This ensures invariant #4 — the show file is self-contained by construction.

## Consequences

**Positive:**
- Self-contained by construction — importing a sound copies it into the bundle, so broken references are structurally impossible
- Directory format allows direct inspection and manual recovery if the app can't open a file
- Sounds can be swapped by replacing files in the `sounds/` folder without opening the app
- JSON cue data is human-readable and diffable (useful for version control)

**Negative:**
- A directory is slightly harder to share than a single file (must zip first, or use the export function)
- Duplicates sound files across shows that use the same sounds (per-show library, no global deduplication)
- Large shows with many long audio files will produce large show file directories

**Neutral:**
- The `.quercus` extension allows OS file association for double-click-to-open
