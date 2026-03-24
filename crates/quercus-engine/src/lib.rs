use quercus_model::{Cue, CueAction, CueId, CueList, Curve, Then};

/// Opaque handle to a playing sound, returned by AudioPlayback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackHandle(pub u64);

/// Playback state reported by Audio Playback on poll.
/// Mirrors kira's PlaybackState (the subset the engine cares about).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Playing,
    Stopped,
}

/// Trait abstracting audio operations (system design: Cue Engine → Audio Playback).
/// Commands: play, fade, fade_out, stop. Queries: state, position.
/// The real implementation wraps kira; queries are lock-free atomic reads.
pub trait AudioPlayback {
    // Commands
    fn play(&self, cue: &Cue) -> Result<PlaybackHandle, String>;
    fn fade(&self, handle: PlaybackHandle, target_volume: f64, duration: f64, curve: Curve) -> Result<(), String>;
    fn fade_out(&self, handle: PlaybackHandle, duration: f64) -> Result<(), String>;
    fn stop(&self, handle: PlaybackHandle) -> Result<(), String>;
    // Queries (polled on tick)
    fn state(&self, handle: PlaybackHandle) -> PlaybackState;
    fn position(&self, handle: PlaybackHandle) -> f64;
}

/// Panic state — Normal or Fading (double-tap escalation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanicState {
    Normal,
    Fading,
}

/// An active cue — currently playing, tracked for panic, fade targeting, and Then resolution.
#[derive(Debug, Clone)]
struct ActiveCue {
    id: CueId,
    handle: PlaybackHandle,
}

/// A pending Then action waiting to resolve on a future tick.
#[derive(Debug, Clone)]
enum PendingThen {
    /// Fire the next cue when the active cue at this handle finishes.
    WhenEnds { handle: PlaybackHandle, next_index: usize },
    /// Fire the next cue after a duration (seconds) from trigger time.
    After { remaining: f64, next_index: usize },
}

/// A cue whose audio is waiting for its delay to expire before playing.
#[derive(Debug, Clone)]
struct PendingDelay {
    cue_index: usize,
    remaining: f64,
}

/// The cueing state machine (domain model: Cue Engine).
/// Tick-driven: commands (GO, Panic) are immediate; reactive behavior
/// (Then chains, Delay timers) resolves when tick() polls audio state.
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
    /// Then actions waiting to resolve on a future tick.
    pending_thens: Vec<PendingThen>,
    /// Cues waiting for their delay to expire before audio plays.
    pending_delays: Vec<PendingDelay>,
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
            pending_thens: Vec::new(),
            pending_delays: Vec::new(),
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
    /// If the fired cue has Then::PlayNext, the next cue fires immediately (same call).
    pub fn go(&mut self) {
        self.fire_at_playhead();
    }

    /// Process time-dependent behavior: poll audio handles, resolve Then chains,
    /// advance delays and timers. Called by the IPC Bridge at ~30Hz.
    pub fn tick(&mut self, elapsed: f64) {
        // Drain completed active cues
        self.active_cues.retain(|active| {
            self.playback.state(active.handle) != PlaybackState::Stopped
        });

        // Resolve pending delays — play audio when delay expires
        let mut delayed_ready: Vec<usize> = Vec::new();
        self.pending_delays.retain_mut(|pd| {
            pd.remaining -= elapsed;
            if pd.remaining <= 0.0 {
                delayed_ready.push(pd.cue_index);
                false
            } else {
                true
            }
        });
        for index in delayed_ready {
            self.play_cue_audio(index);
        }

        // Resolve pending Then actions
        let mut to_fire: Vec<usize> = Vec::new();

        self.pending_thens.retain_mut(|pending| {
            match pending {
                PendingThen::WhenEnds { handle, next_index } => {
                    if self.playback.state(*handle) == PlaybackState::Stopped {
                        to_fire.push(*next_index);
                        false
                    } else {
                        true
                    }
                }
                PendingThen::After { remaining, next_index } => {
                    *remaining -= elapsed;
                    if *remaining <= 0.0 {
                        to_fire.push(*next_index);
                        false
                    } else {
                        true
                    }
                }
            }
        });

        // Fire any cues that resolved this tick
        for index in to_fire {
            self.fire_cue_at(index);
        }
    }

    /// Fire the cue at the current playhead and advance it.
    /// Handles Then::PlayNext by chaining immediately.
    fn fire_at_playhead(&mut self) {
        if self.playhead >= self.cue_list.len() {
            return;
        }
        let index = self.playhead;
        self.playhead += 1;
        self.fire_cue_at(index);
    }

    /// Fire a specific cue by index (used by GO, Then chains, and tick resolution).
    /// Handles delay: if the cue has a delay, action is deferred but Then evaluates immediately.
    fn fire_cue_at(&mut self, index: usize) {
        let cue = match self.cue_list.get(index) {
            Some(c) => c,
            None => return,
        };

        // Snapshot playhead before first active cue (for panic reset)
        if self.active_cues.is_empty() && !cue.is_placeholder() {
            self.pre_active_playhead = Some(index);
        }

        let then = cue.then.clone();
        let action = cue.action.clone();
        let delay = cue.delay;

        // Execute the cue's action — immediately or after delay
        let handle = match action {
            CueAction::Placeholder => None,
            CueAction::PlaySound => {
                if delay > 0.0 {
                    self.pending_delays.push(PendingDelay {
                        cue_index: index,
                        remaining: delay,
                    });
                    None
                } else {
                    self.play_cue_audio(index)
                }
            }
            CueAction::Fade { ref target, target_volume, duration, ref curve } => {
                self.execute_fade(target, target_volume, duration, curve);
                None // fade cues don't produce a handle
            }
        };

        // Evaluate Then behavior
        let next_index = index + 1;
        if next_index >= self.cue_list.len() {
            return; // no next cue to chain to
        }

        match then {
            Then::WaitForGo => {
                self.playhead = next_index;
            }
            Then::PlayNext => {
                self.playhead = next_index + 1;
                self.fire_cue_at(next_index);
            }
            Then::PlayNextWhenEnds => {
                self.playhead = next_index;
                if let Some(h) = handle {
                    self.pending_thens.push(PendingThen::WhenEnds {
                        handle: h,
                        next_index,
                    });
                } else {
                    // Placeholder, fade, or delayed cue — completes immediately for chaining
                    self.playhead = next_index + 1;
                    self.fire_cue_at(next_index);
                }
            }
            Then::PlayNextAfter(duration) => {
                self.playhead = next_index;
                self.pending_thens.push(PendingThen::After {
                    remaining: duration,
                    next_index,
                });
            }
        }
    }

    /// Actually play a cue's audio (called immediately or after delay expires).
    fn play_cue_audio(&mut self, index: usize) -> Option<PlaybackHandle> {
        let cue = self.cue_list.get(index)?;
        if cue.is_placeholder() {
            return None;
        }
        let id = cue.id.clone();
        self.playback.play(cue).ok().map(|h| {
            self.active_cues.push(ActiveCue { id, handle: h });
            h
        })
    }

    /// Execute a fade targeting an active cue by CueId.
    fn execute_fade(&mut self, target: &CueId, target_volume: f64, duration: f64, curve: &Curve) {
        if let Some(active) = self.active_cues.iter().find(|a| &a.id == target) {
            let _ = self.playback.fade(active.handle, target_volume, duration, curve.clone());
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
                self.pending_thens.clear();
                self.pending_delays.clear();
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

    /// Remove a cue by index. Fails if the cue list is locked (invariant #5).
    pub fn remove_cue(&mut self, index: usize) -> Result<Cue, String> {
        if self.locked {
            return Err("cue list is locked".into());
        }
        self.cue_list
            .remove(index)
            .ok_or_else(|| "index out of bounds".into())
    }
}
