use quercus_engine::{AudioPlayback, CueEngine, PlaybackHandle};
use quercus_model::{Cue, CueId, CueList, Then};
use std::cell::RefCell;
use std::rc::Rc;

/// A test double for AudioPlayback that records which cues were played.
struct RecordingPlayback {
    played: Rc<RefCell<Vec<CueId>>>,
    next_handle: RefCell<u64>,
}

impl RecordingPlayback {
    fn new(played: Rc<RefCell<Vec<CueId>>>) -> Self {
        Self {
            played,
            next_handle: RefCell::new(1),
        }
    }
}

impl AudioPlayback for RecordingPlayback {
    fn play(&self, cue: &Cue) -> Result<PlaybackHandle, String> {
        self.played.borrow_mut().push(cue.id.clone());
        let handle = *self.next_handle.borrow();
        *self.next_handle.borrow_mut() += 1;
        Ok(PlaybackHandle(handle))
    }
}

fn make_abc_list() -> CueList {
    CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
        Cue::new(CueId::new("C"), Then::WaitForGo),
    ])
}

/// Scenario: GO fires the on-deck cue and advances the playhead
/// Given a cue list with cues [A, B, C] and the playhead on cue A
/// When the operator presses GO
/// Then cue A begins playing and the playhead advances to cue B
#[test]
fn go_fires_on_deck_cue_and_advances_playhead() {
    let played = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&played));

    let cue_list = make_abc_list();

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // Playhead starts on cue A
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("A")));

    // Operator presses GO
    engine.go();

    // Cue A was played
    assert_eq!(*played.borrow(), vec![CueId::new("A")]);

    // Playhead advanced to B
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: GO works when locked
/// Given a cue list with the lock enabled and the playhead on cue A
/// When the operator presses GO
/// Then cue A begins playing and the playhead advances (invariant #5)
#[test]
fn go_works_when_locked() {
    let played = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&played));

    let mut engine = CueEngine::new(make_abc_list(), Box::new(playback));
    engine.lock();

    assert!(engine.is_locked());

    engine.go();

    assert_eq!(*played.borrow(), vec![CueId::new("A")]);
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: GO in edit view behaves identically to live view
/// Given a cue list in edit view with the playhead on cue A
/// When the operator presses GO
/// Then cue A begins playing with identical behavior to live view (invariant #3)
///
/// Note: The engine has no concept of views — GO always works the same way.
/// This test verifies the invariant by confirming GO behavior is unconditional.
#[test]
fn go_behaves_identically_regardless_of_context() {
    let played = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&played));

    let mut engine = CueEngine::new(make_abc_list(), Box::new(playback));

    // GO once
    engine.go();
    assert_eq!(played.borrow().len(), 1);
    assert_eq!(played.borrow()[0], CueId::new("A"));

    // GO again
    engine.go();
    assert_eq!(played.borrow().len(), 2);
    assert_eq!(played.borrow()[1], CueId::new("B"));
}

/// Scenario: GO on a placeholder cue with no sound
/// Given a cue list with a placeholder cue (no sound assigned) at the playhead
/// When the operator presses GO
/// Then the placeholder cue fires silently (completes immediately),
///      and the playhead advances to the next cue (invariant #9)
#[test]
fn go_on_placeholder_cue_advances_playhead() {
    let played = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&played));

    let cue_list = CueList::new(vec![
        Cue::placeholder(CueId::new("P"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go();

    // Placeholder fires silently — nothing played on audio
    assert!(played.borrow().is_empty());
    // Playhead advanced past the placeholder
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: Skip advances the playhead without firing
/// Given a cue list with the playhead on cue A
/// When the operator presses Skip
/// Then the playhead advances to cue B without firing cue A
#[test]
fn skip_advances_without_firing() {
    let played = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&played));

    let mut engine = CueEngine::new(make_abc_list(), Box::new(playback));

    engine.skip();

    assert!(played.borrow().is_empty());
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: GO at the end of the cue list
/// Given a cue list with the playhead on the last cue
/// When the operator presses GO
/// Then the last cue fires, and the playhead has no on-deck cue
#[test]
fn go_at_end_of_cue_list() {
    let played = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&played));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("Z"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go();

    assert_eq!(*played.borrow(), vec![CueId::new("Z")]);
    assert!(engine.on_deck().is_none());
}
