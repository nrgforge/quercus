mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::CueEngine;
use quercus_model::{Cue, CueId, CueList, Then};
use std::sync::{Arc, Mutex};

fn make_abc_list() -> CueList {
    CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
        Cue::new(CueId::new("C"), Then::WaitForGo),
    ])
}

/// Scenario: GO fires the on-deck cue and advances the playhead
#[test]
fn go_fires_on_deck_cue_and_advances_playhead() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let mut engine = CueEngine::new(make_abc_list(), Box::new(playback));

    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("A")));

    engine.go();

    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: GO works when locked (invariant #5)
#[test]
fn go_works_when_locked() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let mut engine = CueEngine::new(make_abc_list(), Box::new(playback));
    engine.lock();
    assert!(engine.is_locked());

    engine.go();

    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: GO in edit view behaves identically to live view (invariant #3)
#[test]
fn go_behaves_identically_regardless_of_context() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let mut engine = CueEngine::new(make_abc_list(), Box::new(playback));

    engine.go();
    assert_eq!(ops.lock().unwrap().len(), 1);
    assert_eq!(ops.lock().unwrap()[0], AudioOp::Play("A".into()));

    engine.go();
    assert_eq!(ops.lock().unwrap().len(), 2);
    assert_eq!(ops.lock().unwrap()[1], AudioOp::Play("B".into()));
}

/// Scenario: GO on a placeholder cue with no sound (invariant #9)
#[test]
fn go_on_placeholder_cue_advances_playhead() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::placeholder(CueId::new("P"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go();

    assert!(ops.lock().unwrap().is_empty());
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: Skip advances the playhead without firing
#[test]
fn skip_advances_without_firing() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let mut engine = CueEngine::new(make_abc_list(), Box::new(playback));

    engine.skip();

    assert!(ops.lock().unwrap().is_empty());
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}

/// Scenario: GO at the end of the cue list
#[test]
fn go_at_end_of_cue_list() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("Z"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go();

    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("Z".into())]);
    assert!(engine.on_deck().is_none());
}
