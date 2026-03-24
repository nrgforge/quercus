mod common;

use common::{AudioOp, RecordingPlayback};
use quercus_engine::{CueEngine, PlaybackHandle};
use quercus_model::{Cue, CueId, CueList, GroupMode, Then};
use std::sync::{Arc, Mutex};

/// Scenario: Cue Group in-order mode advances on GO
/// Given a cue group G (mode: in order) containing children [C1, C2, C3]
/// When the operator presses GO to fire group G
/// Then child C1 fires, and subsequent GO presses advance through C2, then C3
#[test]
fn cue_group_in_order_advances_on_go() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::group(
            CueId::new("G"),
            Then::WaitForGo,
            GroupMode::InOrder,
            vec![
                Cue::new(CueId::new("C1"), Then::WaitForGo),
                Cue::new(CueId::new("C2"), Then::WaitForGo),
                Cue::new(CueId::new("C3"), Then::WaitForGo),
            ],
        ),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // First GO enters group G and fires C1
    engine.go();
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("C1".into())]);
    // On-deck is C2 (inside the group)
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("C2")));

    // Second GO fires C2
    engine.go();
    assert_eq!(ops.lock().unwrap().len(), 2);
    assert_eq!(ops.lock().unwrap()[1], AudioOp::Play("C2".into()));

    // Third GO fires C3 (last child — group scope completes)
    engine.go();
    assert_eq!(ops.lock().unwrap().len(), 3);
    assert_eq!(ops.lock().unwrap()[2], AudioOp::Play("C3".into()));

    // Group done — playhead returns to parent, on-deck is D
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("D")));

    // Fourth GO fires D
    engine.go();
    assert_eq!(ops.lock().unwrap().len(), 4);
    assert_eq!(ops.lock().unwrap()[3], AudioOp::Play("D".into()));
}

/// Scenario: Cue Group all-at-once mode fires all children
/// Given a cue group G (mode: all at once) containing children [C1, C2, C3]
/// When the operator presses GO to fire group G
/// Then C1, C2, and C3 all fire simultaneously
#[test]
fn cue_group_all_at_once_fires_all_children() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::group(
            CueId::new("G"),
            Then::WaitForGo,
            GroupMode::AllAtOnce,
            vec![
                Cue::new(CueId::new("C1"), Then::WaitForGo),
                Cue::new(CueId::new("C2"), Then::WaitForGo),
                Cue::new(CueId::new("C3"), Then::WaitForGo),
            ],
        ),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO fires group G — all children fire simultaneously
    engine.go();
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("C1".into()),
            AudioOp::Play("C2".into()),
            AudioOp::Play("C3".into()),
        ]
    );

    // Playhead past group, on-deck is D
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("D")));
}

/// Scenario: Cue Group completes when all children complete
/// Given a cue group G (mode: all at once, Then: play next) with children [C1, C2]
///        followed by cue D
/// When group G fires
/// Then cue D fires after C2 (the last child) completes
#[test]
fn cue_group_completes_when_all_children_complete() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::group(
            CueId::new("G"),
            Then::PlayNext,
            GroupMode::AllAtOnce,
            vec![
                Cue::new(CueId::new("C1"), Then::WaitForGo),
                Cue::new(CueId::new("C2"), Then::WaitForGo),
            ],
        ),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO fires group — C1 and C2 play simultaneously
    engine.go();
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("C1".into()),
            AudioOp::Play("C2".into()),
        ]
    );

    // C1 finishes (handle 1), C2 still playing
    ctl.finish(PlaybackHandle(1));
    engine.tick(0.033);
    // D should NOT have fired yet — C2 still playing
    assert_eq!(ops.lock().unwrap().len(), 2);

    // C2 finishes (handle 2) — group completes, Then::PlayNext fires D
    ctl.finish(PlaybackHandle(2));
    engine.tick(0.033);
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("C1".into()),
            AudioOp::Play("C2".into()),
            AudioOp::Play("D".into()),
        ]
    );
}

/// Scenario: Play next inside a group means next sibling
/// Given a cue group G (mode: in order) with children [C1 (Then: play next), C2, C3]
/// When C1 fires
/// Then C2 fires as the next sibling within group G
#[test]
fn play_next_inside_group_means_next_sibling() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::group(
            CueId::new("G"),
            Then::WaitForGo,
            GroupMode::InOrder,
            vec![
                Cue::new(CueId::new("C1"), Then::PlayNext),
                Cue::new(CueId::new("C2"), Then::WaitForGo),
                Cue::new(CueId::new("C3"), Then::WaitForGo),
            ],
        ),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO enters group G — fires C1, C1's PlayNext chains C2 (sibling, not D)
    engine.go();
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("C1".into()),
            AudioOp::Play("C2".into()),
        ]
    );

    // On-deck is C3 (still inside the group), NOT D
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("C3")));
}

/// Scenario: Active cues outside a group persist
/// Given cue X is playing and a cue group G is on deck
/// When the operator presses GO to fire group G
/// Then cue X continues playing — group G does not stop cue X
#[test]
fn active_cues_outside_group_persist() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::new(CueId::new("X"), Then::WaitForGo),
        Cue::group(
            CueId::new("G"),
            Then::WaitForGo,
            GroupMode::AllAtOnce,
            vec![
                Cue::new(CueId::new("C1"), Then::WaitForGo),
                Cue::new(CueId::new("C2"), Then::WaitForGo),
            ],
        ),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // Fire X
    engine.go();
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("X".into())]);

    // Fire group G — X continues, C1 and C2 fire additionally
    engine.go();
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("X".into()),
            AudioOp::Play("C1".into()),
            AudioOp::Play("C2".into()),
        ]
    );
    // No Stop or FadeOut for X — it persists
}

/// Scenario: Nested cue groups compose
/// Given a cue group G containing: child C1, nested group G2 [C2a, C2b], child C3
/// When G fires in order
/// Then C1 fires first, then G2 (executing C2a and C2b per G2's mode), then C3
#[test]
fn nested_cue_groups_compose() {
    let ops = Arc::new(Mutex::new(Vec::new()));
    let (playback, _ctl) = RecordingPlayback::new(Arc::clone(&ops));

    let cue_list = CueList::new(vec![
        Cue::group(
            CueId::new("G"),
            Then::WaitForGo,
            GroupMode::InOrder,
            vec![
                Cue::new(CueId::new("C1"), Then::WaitForGo),
                Cue::group(
                    CueId::new("G2"),
                    Then::WaitForGo,
                    GroupMode::AllAtOnce,
                    vec![
                        Cue::new(CueId::new("C2a"), Then::WaitForGo),
                        Cue::new(CueId::new("C2b"), Then::WaitForGo),
                    ],
                ),
                Cue::new(CueId::new("C3"), Then::WaitForGo),
            ],
        ),
        Cue::new(CueId::new("D"), Then::WaitForGo),
    ]);

    let mut engine = CueEngine::new(cue_list, Box::new(playback));

    // GO → enters G, fires C1
    engine.go();
    assert_eq!(*ops.lock().unwrap(), vec![AudioOp::Play("C1".into())]);

    // GO → fires G2 (all-at-once), C2a and C2b fire simultaneously
    engine.go();
    assert_eq!(
        *ops.lock().unwrap(),
        vec![
            AudioOp::Play("C1".into()),
            AudioOp::Play("C2a".into()),
            AudioOp::Play("C2b".into()),
        ]
    );

    // GO → fires C3 (last child of G, group completes)
    engine.go();
    assert_eq!(ops.lock().unwrap().len(), 4);
    assert_eq!(ops.lock().unwrap()[3], AudioOp::Play("C3".into()));

    // Group G done — on-deck is D
    assert_eq!(engine.on_deck().map(|c| &c.id), Some(&CueId::new("D")));
}
