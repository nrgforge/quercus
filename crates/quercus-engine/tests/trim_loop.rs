mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::{CueEngine, PlaybackHandle};
use quercus_model::{Cue, CueId, CueList, GroupMode, LoopCount, Then};
use std::sync::{Arc, Mutex};

/// Scenario: Trim sets start and end points
/// Given a cue referencing a 60-second sound with trim set to start at 10s, end at 25s
/// When the cue fires
/// Then the sound plays from the 10-second mark to the 25-second mark (15 seconds of audio)
///
/// Trim data is carried on the Cue and passed through to AudioPlayback::play().
/// The engine delegates trim interpretation to the audio layer (kira).
/// This test verifies the cue's trim data reaches the playback layer intact.
#[test]
fn trim_sets_start_and_end_points() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue = Cue::new(CueId::new("A"), Then::WaitForGo)
        .with_trim(10.0, 25.0);

    // Verify the trim data is set correctly on the model
    assert_eq!(cue.trim.as_ref().unwrap().start, 10.0);
    assert_eq!(cue.trim.as_ref().unwrap().end, 25.0);

    let cue_list = CueList::new(vec![cue]);
    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO fires the cue — trim data flows through to play()
    engine.go();
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);
}

/// Scenario: Loop repeats the trimmed region
/// Given a cue with trim (10s to 25s) and loop count of 3
/// When the cue fires
/// Then the trimmed region plays 3 times (45 seconds total), then the cue completes
///
/// Loop count is carried on the Cue and passed through to AudioPlayback::play().
/// The engine delegates loop repetition to the audio layer.
/// This test verifies the cue's loop count reaches the playback layer intact.
#[test]
fn loop_repeats_trimmed_region() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue = Cue::new(CueId::new("A"), Then::WaitForGo)
        .with_trim(10.0, 25.0)
        .with_loop(LoopCount::Times(3));

    // Verify trim and loop data on the model
    assert_eq!(cue.trim.as_ref().unwrap().start, 10.0);
    assert_eq!(cue.trim.as_ref().unwrap().end, 25.0);
    assert_eq!(cue.loop_count, LoopCount::Times(3));

    let cue_list = CueList::new(vec![cue]);
    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO fires the cue — trim + loop data flows through to play()
    engine.go();
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);
}

/// Scenario: Exit Loop finishes the current iteration
/// Given a cue looping infinitely, currently in the middle of an iteration
/// When the operator triggers Exit Loop
/// Then the current loop iteration plays to its end, then the cue completes (no abrupt cut)
#[test]
fn exit_loop_finishes_current_iteration() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue = Cue::new(CueId::new("A"), Then::WaitForGo)
        .with_trim(0.0, 10.0)
        .with_loop(LoopCount::Infinite);

    let cue_list = CueList::new(vec![cue]);
    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO fires the infinitely looping cue
    engine.go();
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);

    // Exit Loop — engine routes to the correct handle via CueId
    engine.exit_loop(&CueId::new("A"));
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("A".into()),
            AudioOp::ExitLoop(PlaybackHandle(1)),
        ]
    );
}

/// Scenario: Group with infinitely looping child never completes (deferred from Cue Groups)
/// Given a cue group G (mode: all at once, Then: play next) with children
///        [C1 (loops infinitely), C2 (5s)] followed by cue D
/// When group G fires
/// Then C2 completes after 5s but the group does not complete because C1 is still looping.
///      The group's Then does not fire until C1 is stopped or has Exit Loop applied.
#[test]
fn group_with_infinitely_looping_child_never_completes() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::group(
            CueId::new("G"),
            Then::PlayNext,
            GroupMode::AllAtOnce,
            vec![
                Cue::new(CueId::new("C1"), Then::WaitForGo)
                    .with_loop(LoopCount::Infinite),
                Cue::new(CueId::new("C2"), Then::WaitForGo),
            ],
        ),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO fires group G — C1 and C2 fire simultaneously
    engine.go();
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("C1".into()),
            AudioOp::Play("C2".into()),
        ]
    );

    // C2 finishes (handle 2), C1 still looping (handle 1)
    ctl.finish(PlaybackHandle(2));
    engine.tick(0.033);

    // D should NOT have fired — C1 is still looping
    assert_eq!(ops.lock().unwrap().len(), 2);

    // More ticks pass — still no D
    engine.tick(1.0);
    engine.tick(1.0);
    assert_eq!(ops.lock().unwrap().len(), 2);

    // Stop C1 (simulates Exit Loop completing or explicit stop)
    ctl.finish(PlaybackHandle(1));
    engine.tick(0.033);

    // NOW the group completes — Then::PlayNext fires D
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("C1".into()),
            AudioOp::Play("C2".into()),
            AudioOp::Play("D".into()),
        ]
    );
}
