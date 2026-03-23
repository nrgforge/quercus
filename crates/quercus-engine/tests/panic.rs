mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::{CueEngine, PanicState, PlaybackHandle};
use quercus_model::{Cue, CueId, CueList, Then};
use std::cell::RefCell;
use std::rc::Rc;

/// Scenario: Panic fades all active cues
/// Given three cues [A, B, C] are currently active (playing simultaneously)
/// When the operator presses Panic
/// Then all three cues begin fading out over the configured panic duration
#[test]
fn panic_fades_all_active_cues() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
        Cue::new(CueId::new("C"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));
    engine.set_panic_fade_duration(5.0);

    // Fire all three cues — they are now active
    engine.go(); // A → handle 1
    engine.go(); // B → handle 2
    engine.go(); // C → handle 3

    ops.borrow_mut().clear(); // clear Play ops to isolate panic behavior

    // Operator presses Panic
    engine.panic();

    // All three cues fading out over configured duration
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
/// Given a panic fade is in progress (cues are fading out)
/// When the operator presses Panic again
/// Then all active cues stop immediately with no fade — hard silence
#[test]
fn second_panic_hard_stops_during_fade() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // Fire two cues
    engine.go(); // A → handle 1
    engine.go(); // B → handle 2

    // First panic — starts fading
    engine.panic();
    assert_eq!(engine.panic_state(), PanicState::Fading);

    ops.borrow_mut().clear(); // isolate second panic

    // Second panic — hard stop
    engine.panic();

    assert_eq!(
        *ops.borrow(),
        vec![
            AudioOp::Stop(PlaybackHandle(1)),
            AudioOp::Stop(PlaybackHandle(2)),
        ]
    );
    assert_eq!(engine.panic_state(), PanicState::Normal);

    // Playhead reset to cue A (where it was before the sequence of GOs)
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("A")));
}

/// Scenario: Panic resets the playhead
/// Given the playhead was on cue A, then the operator pressed GO three times (firing A, B, C)
/// When the operator presses Panic (double-tap to resolve)
/// Then the playhead resets to cue A
#[test]
fn panic_resets_playhead() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
        Cue::new(CueId::new("C"), Then::WaitForGo),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // Playhead starts on A
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("A")));

    // Fire A, B, C — playhead advances to D
    engine.go();
    engine.go();
    engine.go();
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("D")));

    // Panic: fade then hard-stop
    engine.panic(); // fade
    engine.panic(); // hard-stop resolves

    // Playhead resets to A — where it was before the sequence
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("A")));
}

/// Scenario: Panic works regardless of lock state
/// Given the lock is enabled and cues are playing
/// When the operator presses Panic
/// Then all active cues begin fading out (invariant #2 — panic is unconditional)
#[test]
fn panic_works_when_locked() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // A → handle 1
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

/// Scenario: Panic works regardless of view
/// Given the application is in edit view and cues are playing
/// When the operator presses Panic
/// Then all active cues begin fading out (invariant #2)
///
/// Note: The engine has no concept of views — Panic always works the same way.
/// This test verifies the invariant by confirming Panic is unconditional,
/// identical in behavior to panic_works_when_locked (from a different angle).
#[test]
fn panic_works_regardless_of_view() {
    let ops = Rc::new(RefCell::new(Vec::new()));
    let playback = RecordingPlayback::new(Rc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // A → handle 1
    engine.go(); // B → handle 2

    ops.borrow_mut().clear();

    // Panic with no lock, no special state — just the engine as-is
    engine.panic();

    assert_eq!(
        *ops.borrow(),
        vec![
            AudioOp::FadeOut(PlaybackHandle(1), 3.0),
            AudioOp::FadeOut(PlaybackHandle(2), 3.0),
        ]
    );
}
