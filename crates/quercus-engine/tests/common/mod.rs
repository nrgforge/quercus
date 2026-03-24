use quercus_engine::{AudioPlayback, PlaybackHandle, PlaybackState};
use quercus_model::{Cue, Curve};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

/// An operation recorded by the test playback double.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioOp {
    Play(String),
    FadeOut(PlaybackHandle, f64),
    Stop(PlaybackHandle),
    Fade(PlaybackHandle, f64, f64, Curve),
    ExitLoop(PlaybackHandle),
}

impl fmt::Display for AudioOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AudioOp::Play(id) => write!(f, "Play({})", id),
            AudioOp::FadeOut(h, dur) => write!(f, "FadeOut({:?}, {}s)", h, dur),
            AudioOp::Stop(h) => write!(f, "Stop({:?})", h),
            AudioOp::Fade(h, vol, dur, curve) => {
                write!(f, "Fade({:?}, vol={}, {}s, {:?})", h, vol, dur, curve)
            }
            AudioOp::ExitLoop(h) => write!(f, "ExitLoop({:?})", h),
        }
    }
}

/// Per-handle state for the test double.
struct HandleState {
    state: PlaybackState,
    position: f64,
}

/// Shared handle state — allows tests to control audio state
/// after the RecordingPlayback has been moved into the engine.
type HandleMap = Arc<Mutex<HashMap<u64, HandleState>>>;

/// Controller for simulating audio events from tests.
/// Holds a reference to the same handle map used by RecordingPlayback.
pub struct PlaybackController {
    handles: HandleMap,
}

impl PlaybackController {
    /// Mark a handle as stopped (simulates audio finishing).
    pub fn finish(&self, handle: PlaybackHandle) {
        if let Some(hs) = self.handles.lock().unwrap().get_mut(&handle.0) {
            hs.state = PlaybackState::Stopped;
        }
    }

    /// Set the position of a handle (simulates playback progress).
    #[allow(dead_code)]
    pub fn set_position(&self, handle: PlaybackHandle, position: f64) {
        if let Some(hs) = self.handles.lock().unwrap().get_mut(&handle.0) {
            hs.position = position;
        }
    }
}

/// A test double for AudioPlayback that records all operations
/// and allows tests to control per-handle state for tick polling.
pub struct RecordingPlayback {
    pub ops: Arc<Mutex<Vec<AudioOp>>>,
    next_handle: Mutex<u64>,
    handles: HandleMap,
}

impl RecordingPlayback {
    pub fn new(ops: Arc<Mutex<Vec<AudioOp>>>) -> (Self, PlaybackController) {
        let handles: HandleMap = Arc::new(Mutex::new(HashMap::new()));
        let playback = Self {
            ops,
            next_handle: Mutex::new(1),
            handles: Arc::clone(&handles),
        };
        let controller = PlaybackController { handles };
        (playback, controller)
    }
}

impl AudioPlayback for RecordingPlayback {
    fn play(&self, cue: &Cue) -> Result<PlaybackHandle, String> {
        self.ops
            .lock()
            .unwrap()
            .push(AudioOp::Play(cue.id.as_str().to_string()));
        let handle = *self.next_handle.lock().unwrap();
        *self.next_handle.lock().unwrap() += 1;
        self.handles.lock().unwrap().insert(handle, HandleState {
            state: PlaybackState::Playing,
            position: 0.0,
        });
        Ok(PlaybackHandle(handle))
    }

    fn fade(&self, handle: PlaybackHandle, target_volume: f64, duration: f64, curve: Curve) -> Result<(), String> {
        self.ops
            .lock()
            .unwrap()
            .push(AudioOp::Fade(handle, target_volume, duration, curve));
        Ok(())
    }

    fn fade_out(&self, handle: PlaybackHandle, duration: f64) -> Result<(), String> {
        self.ops
            .lock()
            .unwrap()
            .push(AudioOp::FadeOut(handle, duration));
        Ok(())
    }

    fn stop(&self, handle: PlaybackHandle) -> Result<(), String> {
        self.ops.lock().unwrap().push(AudioOp::Stop(handle));
        if let Some(hs) = self.handles.lock().unwrap().get_mut(&handle.0) {
            hs.state = PlaybackState::Stopped;
        }
        Ok(())
    }

    fn exit_loop(&self, handle: PlaybackHandle) -> Result<(), String> {
        self.ops.lock().unwrap().push(AudioOp::ExitLoop(handle));
        Ok(())
    }

    fn state(&self, handle: PlaybackHandle) -> PlaybackState {
        self.handles
            .lock()
            .unwrap()
            .get(&handle.0)
            .map(|hs| hs.state)
            .unwrap_or(PlaybackState::Stopped)
    }

    fn position(&self, handle: PlaybackHandle) -> f64 {
        self.handles
            .lock()
            .unwrap()
            .get(&handle.0)
            .map(|hs| hs.position)
            .unwrap_or(0.0)
    }
}
