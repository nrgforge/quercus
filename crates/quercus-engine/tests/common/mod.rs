use quercus_engine::{AudioPlayback, PlaybackHandle};
use quercus_model::Cue;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// An operation recorded by the test playback double.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioOp {
    Play(String),
    FadeOut(PlaybackHandle, f64),
    Stop(PlaybackHandle),
}

impl fmt::Display for AudioOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AudioOp::Play(id) => write!(f, "Play({})", id),
            AudioOp::FadeOut(h, dur) => write!(f, "FadeOut({:?}, {}s)", h, dur),
            AudioOp::Stop(h) => write!(f, "Stop({:?})", h),
        }
    }
}

/// A test double for AudioPlayback that records all operations.
pub struct RecordingPlayback {
    pub ops: Rc<RefCell<Vec<AudioOp>>>,
    next_handle: RefCell<u64>,
}

impl RecordingPlayback {
    pub fn new(ops: Rc<RefCell<Vec<AudioOp>>>) -> Self {
        Self {
            ops,
            next_handle: RefCell::new(1),
        }
    }
}

impl AudioPlayback for RecordingPlayback {
    fn play(&self, cue: &Cue) -> Result<PlaybackHandle, String> {
        self.ops
            .borrow_mut()
            .push(AudioOp::Play(cue.id.as_str().to_string()));
        let handle = *self.next_handle.borrow();
        *self.next_handle.borrow_mut() += 1;
        Ok(PlaybackHandle(handle))
    }

    fn fade_out(&self, handle: PlaybackHandle, duration: f64) -> Result<(), String> {
        self.ops
            .borrow_mut()
            .push(AudioOp::FadeOut(handle, duration));
        Ok(())
    }

    fn stop(&self, handle: PlaybackHandle) -> Result<(), String> {
        self.ops.borrow_mut().push(AudioOp::Stop(handle));
        Ok(())
    }
}
