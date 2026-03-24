mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::CueEngine;
use quercus_model::{Cue, CueId, CueList, Then};
use std::sync::{Arc, Mutex};

/// Scenario: Delay holds before a cue starts
/// Given cue A has a delay of 2 seconds
/// When cue A is triggered (by GO)
/// Then cue A waits 2 seconds before its sound begins playing
#[test]
fn delay_holds_before_cue_starts() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo).with_delay(2.0),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // triggers A, but audio deferred by 2s delay

    // No audio yet — delay hasn't expired
    assert!(ops.lock().unwrap().is_empty());
    // Playhead advanced past A (cue is triggered, just audio is deferred)
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));

    // Tick 1s — not yet
    engine.tick(1.0);
    assert!(ops.lock().unwrap().is_empty());

    // Tick another 1s — 2s total, delay expires, A plays
    engine.tick(1.0);
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);
}

/// Scenario: Delay combined with Then chain
/// Given cue A (Then: play next) → cue B (delay: 1.5s)
/// When the operator presses GO on cue A
/// Then cue A starts immediately, cue B is triggered immediately by the Then chain,
///      but cue B's sound begins 1.5 seconds after being triggered
#[test]
fn delay_combined_with_then_chain() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::PlayNext),
        Cue::new(CueId::new("B"), Then::WaitForGo).with_delay(1.5),
        Cue::new(CueId::new("C"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // fires A immediately, PlayNext triggers B (but B has 1.5s delay)

    // A plays immediately, B is deferred
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);
    // Playhead on C (both A and B are triggered, B just hasn't played yet)
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("C")));

    // Tick 1s — B's delay not expired
    engine.tick(1.0);
    assert_eq!(ops.lock().unwrap().len(), 1);

    // Tick 0.5s — B's delay expires, B plays
    engine.tick(0.5);
    assert_eq!(
        *ops.lock().unwrap(),
        vec![AudioOp::Play("A".into()), AudioOp::Play("B".into())]
    );
}
