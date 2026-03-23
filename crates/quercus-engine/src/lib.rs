use quercus_model::{Cue, CueList};

/// Opaque handle to a playing sound, returned by AudioPlayback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackHandle(pub u64);

/// Trait abstracting audio operations (system design: Cue Engine → Audio Playback).
/// The engine calls this to play sounds; the real implementation wraps kira.
pub trait AudioPlayback {
    fn play(&self, cue: &Cue) -> Result<PlaybackHandle, String>;
    fn fade_out(&self, handle: PlaybackHandle, duration: f64) -> Result<(), String>;
    fn stop(&self, handle: PlaybackHandle) -> Result<(), String>;
}

/// Panic state — Normal or Fading (double-tap escalation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanicState {
    Normal,
    Fading,
}

/// An active cue — currently playing, tracked for panic.
#[derive(Debug, Clone)]
struct ActiveCue {
    handle: PlaybackHandle,
}

/// The cueing state machine (domain model: Cue Engine).
/// Processes GO, advances the playhead, tracks active cues.
pub struct CueEngine {
    cue_list: CueList,
    playhead: usize,
    locked: bool,
    playback: Box<dyn AudioPlayback>,
    active_cues: Vec<ActiveCue>,
    panic_state: PanicState,
    panic_fade_duration: f64,
    /// Playhead position before the first GO that produced active cues.
    /// Used to reset after panic resolves.
    pre_active_playhead: Option<usize>,
}

impl CueEngine {
    pub fn new(cue_list: CueList, playback: Box<dyn AudioPlayback>) -> Self {
        Self {
            cue_list,
            playhead: 0,
            locked: false,
            playback,
            active_cues: Vec::new(),
            panic_state: PanicState::Normal,
            panic_fade_duration: 3.0,
            pre_active_playhead: None,
        }
    }

    /// Set the panic fade duration in seconds.
    pub fn set_panic_fade_duration(&mut self, duration: f64) {
        self.panic_fade_duration = duration;
    }

    /// The on-deck cue — the next cue that will fire when GO is pressed.
    pub fn on_deck(&self) -> Option<&Cue> {
        self.cue_list.get(self.playhead)
    }

    /// Current panic state.
    pub fn panic_state(&self) -> PanicState {
        self.panic_state
    }

    /// Fire the on-deck cue and advance the playhead (invariant #1).
    /// GO is unconditional — works regardless of lock state or view (invariants #1, #5).
    pub fn go(&mut self) {
        if let Some(cue) = self.cue_list.get(self.playhead) {
            // Snapshot playhead before first active cue (for panic reset)
            if self.active_cues.is_empty() && !cue.is_placeholder {
                self.pre_active_playhead = Some(self.playhead);
            }
            // Placeholder cues fire silently — no audio (invariant #9)
            if !cue.is_placeholder {
                if let Ok(handle) = self.playback.play(cue) {
                    self.active_cues.push(ActiveCue { handle });
                }
            }
            self.playhead += 1;
        }
    }

    /// Panic — fade or hard-stop all active cues (invariant #2).
    /// First press: fade all active cues over the configured duration.
    /// Second press (during fade): hard-stop all cues immediately.
    /// Panic is unconditional — works regardless of lock state or view.
    pub fn panic(&mut self) {
        match self.panic_state {
            PanicState::Normal => {
                for active in &self.active_cues {
                    let _ = self.playback.fade_out(active.handle, self.panic_fade_duration);
                }
                if !self.active_cues.is_empty() {
                    self.panic_state = PanicState::Fading;
                }
            }
            PanicState::Fading => {
                for active in &self.active_cues {
                    let _ = self.playback.stop(active.handle);
                }
                self.active_cues.clear();
                // Reset playhead to where it was before the active sequence
                if let Some(pos) = self.pre_active_playhead.take() {
                    self.playhead = pos;
                }
                self.panic_state = PanicState::Normal;
            }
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
