mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::{CueEngine, PlaybackHandle};
use quercus_model::{Cue, CueId, CueList, Then};
use std::sync::{Arc, Mutex};

/// Scenario: Then wait for GO holds the playhead
/// Given cue A has Then set to "wait for GO"
/// When cue A finishes playing
/// Then the playhead remains on the next cue and no cue fires until GO
#[test]
fn then_wait_for_go_holds_playhead() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // fires A, playhead moves to B

    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));

    // Even after tick, B does not auto-fire (WaitForGo = no pending then)
    engine.tick(0.033);
    assert_eq!(ops.lock().unwrap().len(), 1);
}

/// Scenario: Then play next fires immediately
/// Given cue A has Then set to "play next" and cue B follows
/// When cue A is triggered
/// Then cue B fires immediately after cue A starts
#[test]
fn then_play_next_fires_immediately() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::PlayNext),
        Cue::new(CueId::new("B"), Then::WaitForGo),
        Cue::new(CueId::new("C"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // fires A, PlayNext chains B immediately

    assert_eq!(
        *ops.lock().unwrap(),
        vec![AudioOp::Play("A".into()), AudioOp::Play("B".into())]
    );
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("C")));
}

/// Scenario: Then play next when this ends waits for completion
/// Given cue A has Then set to "play next when this ends" and cue B follows
/// When cue A finishes playing
/// Then cue B fires immediately upon cue A's completion
#[test]
fn then_play_next_when_ends() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::PlayNextWhenEnds),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // fires A, registers pending WhenEnds

    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));

    // Tick while A still playing — nothing happens
    engine.tick(0.033);
    assert_eq!(ops.lock().unwrap().len(), 1);

    // Simulate A finishing
    ctl.finish(PlaybackHandle(1));

    // Tick — engine detects completion, fires B
    engine.tick(0.033);
    assert_eq!(
        *ops.lock().unwrap(),
        vec![AudioOp::Play("A".into()), AudioOp::Play("B".into())]
    );
}

/// Scenario: Then play next after duration fires on a timer
/// Given cue A has Then set to "play next after 3s" and cue B follows
/// When cue A is triggered
/// Then cue B fires 3 seconds later
#[test]
fn then_play_next_after_duration() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::PlayNextAfter(3.0)),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // fires A, starts 3s timer

    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);

    engine.tick(1.0); // 1s elapsed
    assert_eq!(ops.lock().unwrap().len(), 1);

    engine.tick(1.0); // 2s elapsed
    assert_eq!(ops.lock().unwrap().len(), 1);

    engine.tick(1.0); // 3s elapsed — timer expires, B fires
    assert_eq!(
        *ops.lock().unwrap(),
        vec![AudioOp::Play("A".into()), AudioOp::Play("B".into())]
    );
}

/// Scenario: Then chains are deterministic (invariant #8)
/// Given A (PlayNext) → B (PlayNextAfter 2s) → C (WaitForGo)
/// When GO on cue A
/// Then A and B fire simultaneously, C fires 2 seconds later, playhead stops
#[test]
fn then_chains_are_deterministic() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::PlayNext),
        Cue::new(CueId::new("B"), Then::PlayNextAfter(2.0)),
        Cue::new(CueId::new("C"), Then::WaitForGo),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO fires A, PlayNext chains B immediately
    engine.go();
    assert_eq!(
        *ops.lock().unwrap(),
        vec![AudioOp::Play("A".into()), AudioOp::Play("B".into())]
    );

    // B has PlayNextAfter(2.0) — tick 1s, not yet
    engine.tick(1.0);
    assert_eq!(ops.lock().unwrap().len(), 2);

    // Tick another 1s — 2s total, C fires
    engine.tick(1.0);
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("A".into()),
            AudioOp::Play("B".into()),
            AudioOp::Play("C".into()),
        ]
    );

    // C has WaitForGo — playhead on D, no more auto-firing
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("D")));
    engine.tick(1.0);
    assert_eq!(ops.lock().unwrap().len(), 3);
}

/// Scenario: Placeholder cue in a Then chain completes immediately (invariant #9)
/// Given A (PlayNextWhenEnds) → placeholder P (PlayNext) → B
/// When cue A finishes playing
/// Then P fires silently and completes immediately, triggering B
#[test]
fn placeholder_in_then_chain_completes_immediately() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::PlayNextWhenEnds),
        Cue::placeholder(CueId::new("P"), Then::PlayNext),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // fires A, registers WhenEnds pending

    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);

    // Simulate A finishing
    ctl.finish(PlaybackHandle(1));

    // Tick — A completed, fires P (placeholder, silent), P's PlayNext fires B
    engine.tick(0.033);
    assert_eq!(
        *ops.lock().unwrap(),
        vec![AudioOp::Play("A".into()), AudioOp::Play("B".into())]
    );
}
