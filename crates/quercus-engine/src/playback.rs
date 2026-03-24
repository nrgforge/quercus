use quercus_model::{Cue, Curve};

/// Opaque handle to a playing sound, returned by AudioPlayback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackHandle(pub u64);

/// Playback state reported by Audio Playback on poll.
/// Mirrors kira's PlaybackState (the subset the engine cares about).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Playing,
    Stopped,
}

/// Trait abstracting audio operations (system design: Cue Engine → Audio Playback).
/// Commands: play, fade, fade_out, stop, exit_loop. Queries: state, position.
/// The real implementation wraps kira; queries are lock-free atomic reads.
pub trait AudioPlayback {
    // Commands
    fn play(&self, cue: &Cue) -> Result<PlaybackHandle, String>;
    fn fade(&self, handle: PlaybackHandle, target_volume: f64, duration: f64, curve: Curve) -> Result<(), String>;
    fn fade_out(&self, handle: PlaybackHandle, duration: f64) -> Result<(), String>;
    fn stop(&self, handle: PlaybackHandle) -> Result<(), String>;
    fn exit_loop(&self, handle: PlaybackHandle) -> Result<(), String>;
    // Queries (polled on tick)
    fn state(&self, handle: PlaybackHandle) -> PlaybackState;
    fn position(&self, handle: PlaybackHandle) -> f64;
}
