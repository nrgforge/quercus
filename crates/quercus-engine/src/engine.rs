use serde::Serialize;

use quercus_model::{Cue, CueAction, CueId, CueList, Curve, GroupMode, Then};

use crate::playback::{AudioPlayback, PlaybackHandle, PlaybackState};

/// Panic state — Normal or Fading (double-tap escalation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum PanicState {
    Normal,
    Fading,
}

/// Snapshot of a single active cue, for IPC state streaming.
#[derive(Debug, Clone, Serialize)]
pub struct ActiveCueState {
    pub id: String,
    pub position: f64,
    pub state: String,
}

/// Snapshot of the engine's full state, for IPC state streaming at ~30Hz.
#[derive(Debug, Clone, Serialize)]
pub struct EngineSnapshot {
    pub on_deck: Option<String>,
    pub active_cues: Vec<ActiveCueState>,
    pub playhead: usize,
    pub locked: bool,
    pub panic_state: PanicState,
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
    WhenEnds { handle: PlaybackHandle, next_index: usize, scope_depth: usize },
    /// Fire the next cue after a duration (seconds) from trigger time.
    After { remaining: f64, next_index: usize, scope_depth: usize },
}

/// A cue whose action is waiting for its delay to expire.
#[derive(Debug, Clone)]
struct PendingDelay {
    cue: Cue,
    remaining: f64,
}

/// A group waiting for all its children to complete before firing its Then (ADR-005).
#[derive(Debug, Clone)]
struct PendingGroupCompletion {
    /// Handles of children that must all be Stopped.
    child_handles: Vec<PlaybackHandle>,
    /// The group's Then behavior — fires when all children complete.
    then: Then,
    /// Index of the next cue after the group (in the parent scope).
    next_index: usize,
    /// Scope depth of the parent (where the next cue lives).
    scope_depth: usize,
}

/// An active "in order" group scope — scopes the playhead to the group's children (ADR-005).
#[derive(Debug, Clone)]
struct GroupScope {
    children: Vec<Cue>,
    playhead: usize,
}

/// The cueing state machine (domain model: Cue Engine).
/// Tick-driven: commands (GO, Panic) are immediate; reactive behavior
/// (Then chains, Delay timers) resolves when tick() polls audio state.
pub struct CueEngine {
    cue_list: CueList,
    playhead: usize,
    locked: bool,
    playback: Box<dyn AudioPlayback + Send>,
    active_cues: Vec<ActiveCue>,
    panic_state: PanicState,
    panic_fade_duration: f64,
    /// Playhead position before the first GO that produced active cues.
    /// Used to reset after panic resolves.
    pre_active_playhead: Option<usize>,
    /// Then actions waiting to resolve on a future tick.
    pending_thens: Vec<PendingThen>,
    /// Cues waiting for their delay to expire before action executes.
    pending_delays: Vec<PendingDelay>,
    /// Stack of active "in order" group scopes. Innermost scope is last.
    group_stack: Vec<GroupScope>,
    /// Groups waiting for all children to complete before their Then fires.
    pending_groups: Vec<PendingGroupCompletion>,
}

impl CueEngine {
    pub fn new(cue_list: CueList, playback: Box<dyn AudioPlayback + Send>) -> Self {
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
            group_stack: Vec::new(),
            pending_groups: Vec::new(),
        }
    }

    /// Set the panic fade duration in seconds.
    pub fn set_panic_fade_duration(&mut self, duration: f64) {
        self.panic_fade_duration = duration;
    }

    /// The on-deck cue — the next cue that will fire when GO is pressed.
    /// Scope-aware: returns the next child if inside an "in order" group.
    pub fn on_deck(&self) -> Option<&Cue> {
        if let Some(scope) = self.group_stack.last() {
            scope.children.get(scope.playhead)
        } else {
            self.cue_list.get(self.playhead)
        }
    }

    /// Current panic state.
    pub fn panic_state(&self) -> PanicState {
        self.panic_state
    }

    /// Fire the on-deck cue and advance the playhead (invariant #1).
    /// GO is unconditional — works regardless of lock state or view (invariants #1, #5).
    /// Scope-aware: operates within the innermost "in order" group if present.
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

        // Resolve pending delays
        let mut delayed_ready: Vec<Cue> = Vec::new();
        self.pending_delays.retain_mut(|pd| {
            pd.remaining -= elapsed;
            if pd.remaining <= 0.0 {
                delayed_ready.push(pd.cue.clone());
                false
            } else {
                true
            }
        });
        for cue in delayed_ready {
            self.play_audio(&cue);
        }

        // Resolve pending Then actions
        let mut to_fire: Vec<(usize, usize)> = Vec::new(); // (index, scope_depth)

        self.pending_thens.retain_mut(|pending| {
            match pending {
                PendingThen::WhenEnds { handle, next_index, scope_depth } => {
                    if self.playback.state(*handle) == PlaybackState::Stopped {
                        to_fire.push((*next_index, *scope_depth));
                        false
                    } else {
                        true
                    }
                }
                PendingThen::After { remaining, next_index, scope_depth } => {
                    *remaining -= elapsed;
                    if *remaining <= 0.0 {
                        to_fire.push((*next_index, *scope_depth));
                        false
                    } else {
                        true
                    }
                }
            }
        });

        // Fire any cues that resolved this tick
        for (index, scope_depth) in to_fire {
            self.fire_at_index_in_scope(index, scope_depth);
        }

        // Resolve pending group completions — fire group's Then when all children done
        let mut groups_to_fire: Vec<(Then, usize, usize)> = Vec::new();
        self.pending_groups.retain(|pg| {
            let all_done = pg.child_handles.iter().all(|h| {
                self.playback.state(*h) == PlaybackState::Stopped
            });
            if all_done {
                groups_to_fire.push((pg.then.clone(), pg.next_index, pg.scope_depth));
                false
            } else {
                true
            }
        });
        for (then, next_index, scope_depth) in groups_to_fire {
            match then {
                Then::WaitForGo => {}
                Then::PlayNext => {
                    self.fire_at_index_in_scope(next_index, scope_depth);
                }
                Then::PlayNextWhenEnds => {
                    // For groups, WhenEnds = same as PlayNext (group completes = all done)
                    self.fire_at_index_in_scope(next_index, scope_depth);
                }
                Then::PlayNextAfter(duration) => {
                    self.pending_thens.push(PendingThen::After {
                        remaining: duration,
                        next_index,
                        scope_depth,
                    });
                }
            }
        }
    }

    // ── Scope helpers ──

    /// Get the cue list for the current scope (innermost group or top-level).
    fn current_scope_cues(&self) -> &[Cue] {
        if let Some(scope) = self.group_stack.last() {
            &scope.children
        } else {
            self.cue_list.cues()
        }
    }

    /// Get the playhead for the current scope.
    fn current_scope_playhead(&self) -> usize {
        if let Some(scope) = self.group_stack.last() {
            scope.playhead
        } else {
            self.playhead
        }
    }

    /// Set the playhead for the current scope.
    fn set_current_playhead(&mut self, pos: usize) {
        if let Some(scope) = self.group_stack.last_mut() {
            scope.playhead = pos;
        } else {
            self.playhead = pos;
        }
    }

    /// Current scope depth (0 = top-level, 1+ = inside group(s)).
    fn scope_depth(&self) -> usize {
        self.group_stack.len()
    }

    // ── Firing logic ──

    /// Fire the on-deck cue in the current scope and advance the playhead.
    fn fire_at_playhead(&mut self) {
        let cues_len = self.current_scope_cues().len();
        let ph = self.current_scope_playhead();
        if ph >= cues_len {
            // If we're inside a group and the scope is exhausted, pop it
            if !self.group_stack.is_empty() {
                self.group_stack.pop();
                // Playhead in the parent scope was already advanced past the group cue
            }
            return;
        }
        let cue = self.current_scope_cues()[ph].clone();
        self.set_current_playhead(ph + 1);
        self.fire_cue(cue, ph);
    }

    /// Fire a specific cue at a given index within a specific scope depth.
    /// Used by tick() to resolve pending Then actions that may target different scopes.
    fn fire_at_index_in_scope(&mut self, index: usize, scope_depth: usize) {
        let cue = if scope_depth == 0 {
            self.cue_list.get(index).cloned()
        } else if scope_depth <= self.group_stack.len() {
            self.group_stack.get(scope_depth - 1)
                .and_then(|s| s.children.get(index).cloned())
        } else {
            None
        };
        if let Some(cue) = cue {
            self.fire_cue(cue, index);
        }
    }

    /// Core cue firing logic — executes the cue's action and evaluates Then.
    /// Works at any scope level. The cue is already cloned (owned).
    fn fire_cue(&mut self, cue: Cue, index_in_scope: usize) {
        // Snapshot playhead before first active cue (for panic reset)
        if self.active_cues.is_empty()
            && self.group_stack.is_empty()
            && matches!(cue.action, CueAction::PlaySound)
        {
            self.pre_active_playhead = Some(index_in_scope);
        }

        let scope_depth = self.scope_depth();

        // Execute the cue's action
        let handle = match &cue.action {
            CueAction::Placeholder => None,
            CueAction::PlaySound => {
                if cue.delay > 0.0 {
                    self.pending_delays.push(PendingDelay {
                        cue: cue.clone(),
                        remaining: cue.delay,
                    });
                    None
                } else {
                    self.play_audio(&cue)
                }
            }
            CueAction::Fade { target, target_volume, duration, curve } => {
                self.execute_fade(target, *target_volume, *duration, curve);
                None
            }
            CueAction::Group { mode, children } => {
                match mode {
                    GroupMode::AllAtOnce => {
                        // Fire all children immediately, tracking new handles
                        let before = self.active_cues.len();
                        for child in children.clone() {
                            self.fire_cue(child, 0);
                        }
                        // If group's Then requires completion, register pending
                        if !matches!(cue.then, Then::WaitForGo) {
                            let child_handles: Vec<PlaybackHandle> = self.active_cues[before..]
                                .iter()
                                .map(|a| a.handle)
                                .collect();
                            let next_index = index_in_scope + 1;
                            let scope_cues_len = self.current_scope_cues().len();
                            if next_index < scope_cues_len && !child_handles.is_empty() {
                                self.pending_groups.push(PendingGroupCompletion {
                                    child_handles,
                                    then: cue.then.clone(),
                                    next_index,
                                    scope_depth,
                                });
                                self.set_current_playhead(next_index);
                                return; // Then deferred to group completion
                            }
                        }
                    }
                    GroupMode::InOrder => {
                        // Push scope and fire first child
                        let children = children.clone();
                        if let Some(first) = children.first().cloned() {
                            self.group_stack.push(GroupScope {
                                children,
                                playhead: 1, // will fire child 0, next GO fires child 1
                            });
                            self.fire_cue(first, 0);
                        }
                        return; // Group's Then deferred until group scope completes
                    }
                }
                None
            }
        };

        // Evaluate Then behavior within the current scope
        let scope_cues_len = self.current_scope_cues().len();
        let next_index = index_in_scope + 1;

        if next_index >= scope_cues_len {
            // End of current scope
            if !self.group_stack.is_empty() {
                // End of a group — pop scope, parent playhead already advanced
                self.group_stack.pop();
            }
            return;
        }

        match &cue.then {
            Then::WaitForGo => {
                self.set_current_playhead(next_index);
            }
            Then::PlayNext => {
                self.set_current_playhead(next_index + 1);
                let next_cue = self.current_scope_cues()[next_index].clone();
                self.fire_cue(next_cue, next_index);
            }
            Then::PlayNextWhenEnds => {
                self.set_current_playhead(next_index);
                if let Some(h) = handle {
                    self.pending_thens.push(PendingThen::WhenEnds {
                        handle: h,
                        next_index,
                        scope_depth,
                    });
                } else {
                    // Placeholder, fade, group, or delayed cue — completes immediately
                    self.set_current_playhead(next_index + 1);
                    let next_cue = self.current_scope_cues()[next_index].clone();
                    self.fire_cue(next_cue, next_index);
                }
            }
            Then::PlayNextAfter(duration) => {
                self.set_current_playhead(next_index);
                self.pending_thens.push(PendingThen::After {
                    remaining: *duration,
                    next_index,
                    scope_depth,
                });
            }
        }
    }

    /// Play a cue's audio and track it as active.
    fn play_audio(&mut self, cue: &Cue) -> Option<PlaybackHandle> {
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
                self.pending_groups.clear();
                self.group_stack.clear();
                // Reset playhead to where it was before the active sequence
                if let Some(pos) = self.pre_active_playhead.take() {
                    self.playhead = pos;
                }
                self.panic_state = PanicState::Normal;
            }
        }
    }

    /// Exit loop on an active cue — finishes current iteration, then completes.
    pub fn exit_loop(&mut self, cue_id: &CueId) {
        if let Some(active) = self.active_cues.iter().find(|a| &a.id == cue_id) {
            let _ = self.playback.exit_loop(active.handle);
        }
    }

    /// Advance the playhead without firing the on-deck cue.
    pub fn skip(&mut self) {
        let cues_len = self.current_scope_cues().len();
        let ph = self.current_scope_playhead();
        if ph < cues_len {
            self.set_current_playhead(ph + 1);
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

    /// Produce a serializable snapshot of the engine's current state.
    /// Called by the IPC bridge at ~30Hz for state streaming.
    pub fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot {
            on_deck: self.on_deck().map(|c| c.id.as_str().to_owned()),
            active_cues: self.active_cues.iter().map(|a| ActiveCueState {
                id: a.id.as_str().to_owned(),
                position: self.playback.position(a.handle),
                state: match self.playback.state(a.handle) {
                    PlaybackState::Playing => "playing".into(),
                    PlaybackState::Stopped => "stopped".into(),
                },
            }).collect(),
            playhead: self.playhead,
            locked: self.locked,
            panic_state: self.panic_state,
        }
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
