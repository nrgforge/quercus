# Product Discovery: Quercus

*2026-03-23*

## Stakeholder Map

### Direct Stakeholders

**Sound Designer** — The person who builds the cue list during pre-production and tech rehearsal. Imports audio files, sets trim points, programs timing and fades, organizes cues by scene. In community theater, often the same person as the operator. Needs fast iteration: add, reorder, re-time, and audition cues while 30 people wait during tech rehearsal.

**Sound Operator** — The person at the laptop during a live show, pressing GO. In community theater, usually the sound designer wearing a second hat — and usually self-cueing (watching the stage and pressing GO on their own judgment, not waiting for a stage manager's call). Needs to glance at the screen and immediately know what's next. Eyes are mostly on the stage, not the laptop.

**Emergency Operator** — The person who has never touched the software but needs to run the show because the regular operator is unavailable. The light board op sitting next to the sound person. Needs to see GO, press it, read the cue note ("when Joann says 'how's it hangin'"), and trust that the right thing happens. This is a real scenario and a UX bar worth designing to.

**Creative Team (Director / Playwright / Producer / Cast)** — The people who specify and curate what sounds are needed. Communicate in emotional and narrative terms ("something eerie here," "that needs to start sooner"). May audition options during rehearsal. In community theater, these roles often overlap and the boundary between "creative direction" and "sound design" is fluid.

**Stage Manager** — Calls cues over headset in the traditional workflow ("Sound 47, GO"). Doesn't touch the software directly. Needs cue numbers that are stable and match the prompt book. In community theater, may not be present or may not call sound cues — the operator self-cues instead.

### Indirect Stakeholders

**Performers** — Hear the results. A late cue or wrong sound breaks concentration and immersion. Never interact with the software.

**Audience** — Experiences the output. Unaware of the software unless something goes wrong.

**Venue / Organization** — Owns the hardware (laptop, speakers). Cares about cost (free), compatibility (runs on existing machines — Windows, Mac, or Linux), and portability (can hand the show file to a different machine or a different person).

## Jobs and Mental Models

### Sound Designer

**Jobs:**
- Pull in sounds from various sources quickly (files on disk, downloads, recordings)
- Build a cue list that mirrors the script's structure, organized by scene
- Shape each cue — volume, trim, fade, timing relative to other cues
- Layer sounds (ambience + music + spot effects playing concurrently)
- Iterate fast during tech rehearsal: add cues between existing ones, reorder, re-time, audition — all while rehearsal continues
- Hand off a finished show file that someone else can operate without explanation

**Mental model:** "I'm building a sequence of sound moments that align to the script. Each moment might be a single sound or a layered composition. The cue list is my score — it tells whoever is operating what to do and when. I need to hear exactly what the audience will hear while I'm building it."

**Peak stress moment: tech rehearsal.** This is where the software gets its heaviest workout. The designer must rearrange cues on the fly, pull from a pre-curated sound library (sounds gathered but not yet placed in the show), use placeholder cues to hold position and timing before the final sound is chosen, shape fades and volume in real-time while hearing them, and orchestrate layered sounds — all while 30 people wait. UX smoothness in this moment matters more than anywhere else in the product.

### Sound Operator

**Jobs:**
- Watch the stage (or listen for the stage manager's call) and press GO at the right moment
- See at a glance what's playing, what's on deck, and any notes for the next cue
- Handle the unexpected — panic stop, skip a cue, re-fire something
- Not break anything during the show (no accidental edits, no wrong button)

**Mental model:** "I see a list. The next cue is highlighted. I press GO when the moment comes. I need to trust that what fires is exactly what was programmed. I don't want to think about the software — I want to watch the stage."

### Emergency Operator

**Jobs:**
- Press GO when told to (or when the cue note says to)
- Read the cue note to know when to press GO
- Stop everything if something goes wrong

**Mental model:** "I've never used this before. I need to see one big button and a note that tells me when to press it. Nothing else matters."

### Creative Team

**Jobs:**
- Communicate what sounds are needed and where, in emotional/narrative language
- Audition options during rehearsal ("play that again, but quieter")
- Make timing decisions ("that needs to start sooner" / "hold that longer")
- Discover new cue needs during tech rehearsal ("we need rain here")

**Mental model:** "Sound supports the story. I describe what I want. Someone else makes it happen technically. I need to hear it to know if it's right."

### Stage Manager

**Jobs:**
- See the cue list to call cues accurately ("Sound 47, GO")
- Trust that cue numbers are stable and match the prompt book
- Possibly write operator notes into the cue list

**Mental model:** "Cues have numbers. I call the number, the operator executes. The numbers in my prompt book must match the numbers on the screen."

## Value Tensions

- **Power vs. simplicity:** QLab's depth is what makes it the standard, but Quercus's target user is a volunteer who needs to be productive in 30 minutes. How much timing/sequencing complexity do we expose in the default view before the UI becomes intimidating? The "Then" framing (see vocabulary) is an attempt to resolve this, but the tension will recur with every new feature.

- **Designer workflow vs. operator workflow:** The designer needs fast iteration — add, reorder, re-time, audition. The operator needs stability — nothing moves, nothing changes, just GO. These are usually the same person in community theater. Edit view and live view address this, with a lock toggle as a safety net rather than a mode gate. The question: is switching between views during tech rehearsal fluid enough, or does it become friction?

- **Fidelity to QLab vs. plain language:** QLab's vocabulary is industry standard among professionals. But most Quercus users have never used QLab. Plain language ("delay before" instead of "pre-wait," "then: play next" instead of "auto-continue") reduces the learning curve but may confuse someone migrating from QLab. Can both vocabularies coexist, or does that create more confusion?

- **Usability vs. pixel-perfect cross-platform parity:** Tauri's webview renders differently on each OS. Reliability and usability matter more than visual consistency. The UI should be as simple as it needs to be — no unnecessary chrome — and work correctly everywhere, even if it doesn't look identical everywhere.

## Assumption Inversions

| Assumption | Inverted Form | Implications |
|---|---|---|
| The cue list mirrors the script (scenes/acts) | What if cues cut across scenes or are organized by sound type? | Support both script-order and non-linear grouping. Scenes are real but shouldn't be the only organizational axis. |
| One person builds and operates the show | What if the designer hands off to a different operator? (Sick on show night) | The show file must be self-explanatory. Cue notes, clear naming, and a self-contained format matter even for community theater. The "emergency operator" is a real stakeholder. |
| The operator watches the stage and self-cues | What if they're in a booth with no sightline? | Audio monitor / cue light integration may matter. Not MVP, but don't design assuming stage visibility. |
| QLab's vocabulary is the right vocabulary | What if QLab's terms confuse people who've never used QLab? | Most community theater sound ops have not used QLab. Plain language first, technical terms available for those who want them. |
| Audio files are prepared in advance | What if the designer needs to find or pull in sounds during tech rehearsal? | Import workflow must be frictionless — drag-and-drop from desktop, file browser, minimal ceremony. Don't assume a tidy folder of pre-edited WAVs. |
| Users will install a desktop app on their own machine | What if the venue's laptop is locked down? | A portable/USB-run option could matter for school and venue contexts. Not MVP — Tauri's architecture could support a browser-based fork later. |

## Product Vocabulary

| User Term | Stakeholder | Context | Notes |
|---|---|---|---|
| Cue | All | A single action in the show — play a sound, fade a sound, wait | The atomic unit. Everyone understands "cue." |
| Cue list | All | The ordered sequence of everything that happens | Script-order by default, supports reordering |
| GO | Operator | Fire the next cue | The primary interaction. Must be unmissable on screen. |
| On deck | Operator | The next cue that will fire when GO is pressed | Plainer than QLab's "standing by." |
| Playing / Active | Operator | Sounds currently running | Visible in the live view with progress and per-cue controls |
| Section | Designer | A named container organizing cues into show divisions: pre-show, acts, intermission, post-show, or any user-defined grouping | Organizational, not functional — doesn't change playback behavior. Generalized from "scene" to accommodate full show structure. |
| Cue Group | Designer | A container of cues with a playback behavior: in order, all at once, or as a playlist | "Group" alone is too vague; "Cue Group" anchors it to the domain |
| Fade | Designer | Smoothly change a playing sound's volume over time | Just "fade," not "fade cue" |
| Delay | Designer | Wait time before a cue starts | QLab's "pre-wait" in plain language |
| Then | Designer | What happens after this cue finishes | Replaces QLab's continue modes. "Then: wait for GO" / "Then: play next" / "Then: play next when this ends" / "Then: play next after 2s" |
| Panic | Operator | Stop everything immediately | Universal term, kept as-is |
| Show file | Both | Everything for one production bundled together — cues and audio files | Self-contained, transferable between machines |
| Lock | Both | Prevent accidental changes to the cue list | Toggle, not a mode. Safety net, not ceremony. |
| Live view | Operator | Stripped-down display for running the show | GO button, on deck, active cues, cue notes. Designed for glancing, not reading. |
| Edit view | Designer | Full display for building the show | All properties, drag-and-drop, timing, trim, organization |
| Cue note | Both | Instructions attached to a cue visible in live view | "When Joann says 'how's it hangin'" — the operator's lifeline |
| Sound library | Designer | A collection of curated sounds available to drag into the cue list | Separate from the cue list itself — sounds gathered but not yet placed in the show |
| Placeholder cue | Designer | A cue holding position and timing in the sequence before the final sound is chosen | Used during tech rehearsal. Holds the "where and when," defers the "what." Cue note describes the intent. |
