use serde::{Deserialize, Serialize};

/// Unique identifier for a cue within a cue list (invariant #6).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CueId(String);

impl CueId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What happens after a cue's action completes (ADR-003, ADR-005).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Then {
    /// Wait for the operator to press GO.
    WaitForGo,
    /// Fire the next cue immediately.
    PlayNext,
    /// Fire the next cue when this cue finishes playing.
    PlayNextWhenEnds,
    /// Fire the next cue after a duration (seconds).
    PlayNextAfter(f64),
}

/// The shape of a fade's volume transition (domain model: Curve).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Curve {
    Linear,
}

/// Playback mode for a cue group (ADR-005).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GroupMode {
    /// GO advances through children one at a time.
    InOrder,
    /// All children fire simultaneously on a single GO.
    AllAtOnce,
}

/// What a cue does when it fires (domain model: Cue Action).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CueAction {
    /// Play the cue's associated sound file.
    PlaySound,
    /// Hold position but produce no sound (invariant #9).
    Placeholder,
    /// Fade an active cue's volume to a target level over a duration.
    Fade {
        target: CueId,
        target_volume: f64,
        duration: f64,
        curve: Curve,
    },
    /// A group of child cues with a playback mode (ADR-005).
    Group {
        mode: GroupMode,
        children: Vec<Cue>,
    },
}

/// A reference to an audio file within the show (domain model: Sound).
/// The path is relative to the show file root (e.g., "sounds/thunder.wav").
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Sound(String);

impl Sound {
    pub fn new(path: impl Into<String>) -> Self {
        Self(path.into())
    }

    pub fn path(&self) -> &str {
        &self.0
    }
}

/// Non-destructive start and end points within a sound (domain model: Trim).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trim {
    /// Start point in seconds.
    pub start: f64,
    /// End point in seconds.
    pub end: f64,
}

/// How many times to repeat the trimmed region.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LoopCount {
    /// Play once (no looping).
    Once,
    /// Repeat a specific number of times.
    Times(u32),
    /// Loop indefinitely until Exit Loop or Stop.
    Infinite,
}

/// A single action in a show (domain model: Cue).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub id: CueId,
    pub then: Then,
    pub action: CueAction,
    /// The audio file this cue plays (None for placeholders, fades, groups).
    pub sound: Option<Sound>,
    /// Wait time in seconds before the cue's action begins, counted from trigger.
    pub delay: f64,
    /// Non-destructive start/end points within the sound.
    pub trim: Option<Trim>,
    /// How many times to repeat the trimmed region.
    pub loop_count: LoopCount,
}

impl Cue {
    pub fn new(id: CueId, then: Then) -> Self {
        Self {
            id,
            then,
            action: CueAction::PlaySound,
            sound: None,
            delay: 0.0,
            trim: None,
            loop_count: LoopCount::Once,
        }
    }

    /// A placeholder cue occupies a position in the cue list but has no sound.
    /// It fires silently — completing immediately — rather than being skipped (invariant #9).
    pub fn placeholder(id: CueId, then: Then) -> Self {
        Self {
            id,
            then,
            action: CueAction::Placeholder,
            sound: None,
            delay: 0.0,
            trim: None,
            loop_count: LoopCount::Once,
        }
    }

    /// Create a fade cue that targets an active cue's volume.
    pub fn fade(id: CueId, then: Then, target: CueId, target_volume: f64, duration: f64, curve: Curve) -> Self {
        Self {
            id,
            then,
            action: CueAction::Fade { target, target_volume, duration, curve },
            sound: None,
            delay: 0.0,
            trim: None,
            loop_count: LoopCount::Once,
        }
    }

    /// Create a cue group containing child cues (ADR-005).
    pub fn group(id: CueId, then: Then, mode: GroupMode, children: Vec<Cue>) -> Self {
        Self {
            id,
            then,
            action: CueAction::Group { mode, children },
            sound: None,
            delay: 0.0,
            trim: None,
            loop_count: LoopCount::Once,
        }
    }

    /// Whether this cue is a placeholder (convenience for engine logic).
    pub fn is_placeholder(&self) -> bool {
        matches!(self.action, CueAction::Placeholder)
    }

    /// Get the children if this cue is a group.
    pub fn children(&self) -> Option<&[Cue]> {
        match &self.action {
            CueAction::Group { children, .. } => Some(children),
            _ => None,
        }
    }

    /// Get the group mode if this cue is a group.
    pub fn group_mode(&self) -> Option<&GroupMode> {
        match &self.action {
            CueAction::Group { mode, .. } => Some(mode),
            _ => None,
        }
    }

    /// Set the sound file reference.
    pub fn with_sound(mut self, sound: Sound) -> Self {
        self.sound = Some(sound);
        self
    }

    /// Create a cue with a delay before its action begins.
    pub fn with_delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }

    /// Set trim points (start and end in seconds).
    pub fn with_trim(mut self, start: f64, end: f64) -> Self {
        self.trim = Some(Trim { start, end });
        self
    }

    /// Set the loop count.
    pub fn with_loop(mut self, count: LoopCount) -> Self {
        self.loop_count = count;
        self
    }
}

/// An ordered sequence of cues (domain model: Cue List).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CueList {
    cues: Vec<Cue>,
}

impl CueList {
    pub fn new(cues: Vec<Cue>) -> Self {
        Self { cues }
    }

    pub fn cues(&self) -> &[Cue] {
        &self.cues
    }

    pub fn len(&self) -> usize {
        self.cues.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cues.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&Cue> {
        self.cues.get(index)
    }

    /// Remove the cue at the given index. Returns the removed cue.
    pub fn remove(&mut self, index: usize) -> Option<Cue> {
        if index < self.cues.len() {
            Some(self.cues.remove(index))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cue_id_equality() {
        assert_eq!(CueId::new("A"), CueId::new("A"));
        assert_ne!(CueId::new("A"), CueId::new("B"));
    }

    #[test]
    fn cue_list_construction() {
        let list = CueList::new(vec![
            Cue::new(CueId::new("1"), Then::WaitForGo),
            Cue::new(CueId::new("2"), Then::PlayNext),
        ]);
        assert_eq!(list.len(), 2);
        assert_eq!(list.get(0).unwrap().id, CueId::new("1"));
    }
}
