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

/// A single action in a show (domain model: Cue).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cue {
    pub id: CueId,
    pub then: Then,
    /// A placeholder cue holds position but has no sound (invariant #9).
    pub is_placeholder: bool,
    /// Wait time in seconds before the cue's sound begins, counted from trigger.
    pub delay: f64,
}

impl Cue {
    pub fn new(id: CueId, then: Then) -> Self {
        Self {
            id,
            then,
            is_placeholder: false,
            delay: 0.0,
        }
    }

    /// A placeholder cue occupies a position in the cue list but has no sound.
    /// It fires silently — completing immediately — rather than being skipped (invariant #9).
    pub fn placeholder(id: CueId, then: Then) -> Self {
        Self {
            id,
            then,
            is_placeholder: true,
            delay: 0.0,
        }
    }

    /// Create a cue with a delay before its sound plays.
    pub fn with_delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }
}

/// An ordered sequence of cues (domain model: Cue List).
#[derive(Debug, Clone, Serialize, Deserialize)]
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
