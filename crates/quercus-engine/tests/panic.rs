mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::{CueEngine, PanicState, PlaybackHandle};
use quercus_model::{Cue, CueId, CueList, Then};
use std::cell::RefCell;
use std::rc::Rc;

/// Scenario: Panic fades all active cues
#[test]
fn panic_fades_all_active_cues() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
        Cue::new(CueId::new("C"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));
    engine.set_panic_fade_duration(5.0);

    engine.go();
    engine.go();
    engine.go();

    ops.borrow_mut().clear();

    engine.panic();

    assert_eq!(
        *ops.borrow(),
        vec![
            AudioOp::FadeOut(PlaybackHandle(1), 5.0),
            AudioOp::FadeOut(PlaybackHandle(2), 5.0),
            AudioOp::FadeOut(PlaybackHandle(3), 5.0),
        ]
    );
    assert_eq!(engine.panic_state(), PanicState::Fading);
}

/// Scenario: Second panic hard-stops during fade
#[test]
fn second_panic_hard_stops_during_fade() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go();
    engine.go();

    engine.panic();
    assert_eq!(engine.panic_state(), PanicState::Fading);

    ops.borrow_mut().clear();

    engine.panic();

    assert_eq!(
        *ops.borrow(),
        vec![
            AudioOp::Stop(PlaybackHandle(1)),
            AudioOp::Stop(PlaybackHandle(2)),
        ]
    );
    assert_eq!(engine.panic_state(), PanicState::Normal);
    // Playhead reset to cue A
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("A")));
}

/// Scenario: Panic resets the playhead
#[test]
fn panic_resets_playhead() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
        Cue::new(CueId::new("C"), Then::WaitForGo),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("A")));

    engine.go();
    engine.go();
    engine.go();
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("D")));

    engine.panic(); // fade
    engine.panic(); // hard-stop

    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("A")));
}

/// Scenario: Panic works regardless of lock state (invariant #2)
#[test]
fn panic_works_when_locked() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go();
    engine.lock();
    assert!(engine.is_locked());

    ops.borrow_mut().clear();

    engine.panic();

    assert_eq!(
        *ops.borrow(),
        vec![AudioOp::FadeOut(PlaybackHandle(1), 3.0)]
    );
    assert_eq!(engine.panic_state(), PanicState::Fading);
}

/// Scenario: Panic works regardless of view (invariant #2)
#[test]
fn panic_works_regardless_of_view() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go();
    engine.go();

    ops.borrow_mut().clear();

    engine.panic();

    assert_eq!(
        *ops.borrow(),
        vec![
            AudioOp::FadeOut(PlaybackHandle(1), 3.0),
            AudioOp::FadeOut(PlaybackHandle(2), 3.0),
        ]
    );
}
