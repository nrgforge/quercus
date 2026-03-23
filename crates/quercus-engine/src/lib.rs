use quercus_model::{Cue, CueList};

/// Opaque handle to a playing sound, returned by AudioPlayback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackHandle(pub u64);

/// Trait abstracting audio operations (system design: Cue Engine → Audio Playback).
/// The engine calls this to play sounds; the real implementation wraps kira.
pub trait AudioPlayback {
    fn play(&self, cue: &Cue) -> Result<PlaybackHandle, String>;
}

/// The cueing state machine (domain model: Cue Engine).
/// Processes GO, advances the playhead, tracks active cues.
pub struct CueEngine {
    cue_list: CueList,
    playhead: usize,
    locked: bool,
    playback: Box<dyn AudioPlayback>,
}

impl CueEngine {
    pub fn new(cue_list: CueList, playback: Box<dyn AudioPlayback>) -> Self {
        Self {
            cue_list,
            playhead: 0,
            locked: false,
            playback,
        }
    }

    /// The on-deck cue — the next cue that will fire when GO is pressed.
    pub fn on_deck(&self) -> Option<&Cue> {
        self.cue_list.get(self.playhead)
    }

    /// Fire the on-deck cue and advance the playhead (invariant #1).
    /// GO is unconditional — works regardless of lock state or view (invariants #1, #5).
    pub fn go(&mut self) {
        if let Some(cue) = self.cue_list.get(self.playhead) {
            // Placeholder cues fire silently — no audio (invariant #9)
            if !cue.is_placeholder {
                let _ = self.playback.play(cue);
            }
            self.playhead += 1;
        }
    }

    /// Advance the playhead without firing the on-deck cue.
    pub fn skip(&mut self) {
        if self.playhead < self.cue_list.len() {
            self.playhead += 1;
        }
    }

    /// Toggle the lock — prevents edits but never playback (invariant #5).
    pub fn lock(&mut self) {
        self.locked = true;
    }

    /// Remove the lock.
    pub fn unlock(&mut self) {
        self.locked = false;
    }

    /// Whether the cue list is locked.
    pub fn is_locked(&self) -> bool {
        self.locked
    }
}
