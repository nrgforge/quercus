mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::CueEngine;
use quercus_model::{Cue, CueId, CueList, Then};
use std::cell::RefCell;
use std::rc::Rc;

/// Scenario: Lock prevents cue edits
/// Given the lock is enabled
/// When the designer attempts to reorder, delete, or modify a cue's properties
/// Then the action is prevented — the cue list is unchanged
#[test]
fn lock_prevents_cue_edits() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
        Cue::new(CueId::new("C"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));
    engine.lock();

    // Attempt to remove a cue — should fail
    let result = engine.remove_cue(1);
    assert!(result.is_err());

    // Cue list unchanged — B is still at index 1 (on-deck after skipping A)
    engine.skip();
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: Lock does not prevent playback
/// Given the lock is enabled
/// When the operator presses GO, Panic, Stop, Pause, or Resume
/// Then the playback action executes normally (invariant #5)
#[test]
fn lock_does_not_prevent_playback() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));
    engine.lock();
    assert!(engine.is_locked());

    // GO works when locked
    engine.go();
    assert_eq!(*ops.borrow(), vec![AudioOp::Play("A".into())]);
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));

    // Panic works when locked
    engine.panic();
    assert_eq!(engine.panic_state(), quercus_engine::PanicState::Fading);
}
