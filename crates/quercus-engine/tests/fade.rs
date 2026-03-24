mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::{CueEngine, PlaybackHandle};
use quercus_model::{Cue, CueId, CueList, Curve, Then};
use std::sync::{Arc, Mutex};

/// Scenario: Fade smoothly transitions volume
/// Given cue A is playing at full volume
/// When a fade targeting cue A is triggered (target volume: 0, duration: 3s, curve: linear)
/// Then cue A's volume transitions from full to zero over 3 seconds with a linear curve
#[test]
fn fade_smoothly_transitions_volume() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::fade(
            CueId::new("F"),
            Then::WaitForGo,
            CueId::new("A"),
            0.0,
            3.0,
            Curve::Linear,
        ),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // fires A (play sound)
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("A".into())]);

    engine.go(); // fires F (fade cue A to 0 over 3s)
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("A".into()),
            AudioOp::Fade(PlaybackHandle(1), 0.0, 3.0, Curve::Linear),
        ]
    );
}

/// Scenario: Fade as a cue in the cue list
/// Given a cue list with: cue A (play sound), cue F (fade cue A to 0 over 4s)
/// When cue A is playing and the operator presses GO to fire cue F
/// Then cue A begins fading to zero over 4 seconds
#[test]
fn fade_as_a_cue_in_the_cue_list() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("A"), Then::WaitForGo),
        Cue::fade(
            CueId::new("F"),
            Then::WaitForGo,
            CueId::new("A"),
            0.0,
            4.0,
            Curve::Linear,
        ),
        Cue::new(CueId::new("B"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    engine.go(); // fires A
    engine.go(); // fires F — fades A over 4s

    // Fade command dispatched to audio playback targeting A's handle
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("A".into()),
            AudioOp::Fade(PlaybackHandle(1), 0.0, 4.0, Curve::Linear),
        ]
    );

    // Playhead advanced past F to B
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("B")));
}
