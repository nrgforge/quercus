use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::sound::PlaybackState as KiraPlaybackState;
use kira::{AudioManager, AudioManagerSettings, DefaultBackend, Easing, Tween};

use quercus_engine::{AudioPlayback, PlaybackHandle, PlaybackState};
use quercus_model::{Cue, Curve, LoopCount};

/// Kira-backed audio playback (ADR-002, invariant #7).
///
/// Wraps kira's AudioManager to implement the engine's AudioPlayback trait.
/// Sound paths from `Cue.sound` are resolved relative to `show_root`.
/// Fades delegate to kira's tween system — they run on the audio thread,
/// not via application-side polling.
pub struct KiraPlayback {
    manager: RefCell<AudioManager>,
    handles: RefCell<HashMap<u64, HandleState>>,
    next_id: Cell<u64>,
    show_root: PathBuf,
}

struct HandleState {
    handle: StaticSoundHandle,
    /// For Times(n): remaining iterations after the first play-through.
    remaining_loops: Option<u32>,
    /// Last observed position, for detecting loop wraps.
    last_position: f64,
}

impl KiraPlayback {
    /// Create a new KiraPlayback backed by the default audio device.
    /// `show_root` is the show file root directory for resolving Sound paths.
    pub fn new(show_root: impl Into<PathBuf>) -> Result<Self, String> {
        let manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())
            .map_err(|e| format!("failed to create audio manager: {}", e))?;

        Ok(Self {
            manager: RefCell::new(manager),
            handles: RefCell::new(HashMap::new()),
            next_id: Cell::new(1),
            show_root: show_root.into(),
        })
    }

    fn allocate_id(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        id
    }

    /// Convert linear volume (0.0–1.0) to decibels.
    fn linear_to_db(volume: f64) -> f32 {
        if volume <= 0.0 {
            -60.0 // effectively silent
        } else {
            (20.0 * volume.log10()) as f32
        }
    }

    fn map_easing(curve: Curve) -> Easing {
        match curve {
            Curve::Linear => Easing::Linear,
        }
    }
}

impl AudioPlayback for KiraPlayback {
    fn play(&self, cue: &Cue) -> Result<PlaybackHandle, String> {
        let sound_ref = cue
            .sound
            .as_ref()
            .ok_or_else(|| "cue has no sound reference".to_string())?;

        let path = self.show_root.join(sound_ref.path());

        // Load sound data from file
        let mut sound_data = StaticSoundData::from_file(&path)
            .map_err(|e| format!("failed to load {}: {}", path.display(), e))?;

        // Apply trim via slice — kira treats the slice as the whole sound
        if let Some(ref trim) = cue.trim {
            sound_data = sound_data.slice(trim.start..trim.end);
        }

        // Apply loop settings
        let remaining_loops = match &cue.loop_count {
            LoopCount::Once => None,
            LoopCount::Infinite => {
                // Loop the entire (possibly sliced) region forever
                sound_data = sound_data.loop_region(..);
                None
            }
            LoopCount::Times(n) => {
                if *n > 1 {
                    // Use kira's infinite loop, track iterations ourselves
                    sound_data = sound_data.loop_region(..);
                    Some(n - 1) // first play-through is iteration 1
                } else {
                    None // Times(1) = play once
                }
            }
        };

        // Play the sound
        let kira_handle = self
            .manager
            .borrow_mut()
            .play(sound_data)
            .map_err(|e| format!("playback failed: {}", e))?;

        let id = self.allocate_id();

        self.handles.borrow_mut().insert(
            id,
            HandleState {
                handle: kira_handle,
                remaining_loops,
                last_position: 0.0,
            },
        );

        Ok(PlaybackHandle(id))
    }

    fn fade(
        &self,
        handle: PlaybackHandle,
        target_volume: f64,
        duration: f64,
        curve: Curve,
    ) -> Result<(), String> {
        let mut handles = self.handles.borrow_mut();
        let state = handles
            .get_mut(&handle.0)
            .ok_or_else(|| "unknown handle".to_string())?;

        let db = Self::linear_to_db(target_volume);

        state.handle.set_volume(
            kira::Decibels(db),
            Tween {
                duration: Duration::from_secs_f64(duration),
                easing: Self::map_easing(curve),
                ..Default::default()
            },
        );

        Ok(())
    }

    fn fade_out(&self, handle: PlaybackHandle, duration: f64) -> Result<(), String> {
        let mut handles = self.handles.borrow_mut();
        let state = handles
            .get_mut(&handle.0)
            .ok_or_else(|| "unknown handle".to_string())?;

        // stop() with a tween fades to silence then stops
        state.handle.stop(Tween {
            duration: Duration::from_secs_f64(duration),
            ..Default::default()
        });

        Ok(())
    }

    fn stop(&self, handle: PlaybackHandle) -> Result<(), String> {
        let mut handles = self.handles.borrow_mut();
        let state = handles
            .get_mut(&handle.0)
            .ok_or_else(|| "unknown handle".to_string())?;

        state.handle.stop(Tween::default());
        Ok(())
    }

    fn exit_loop(&self, handle: PlaybackHandle) -> Result<(), String> {
        let mut handles = self.handles.borrow_mut();
        let state = handles
            .get_mut(&handle.0)
            .ok_or_else(|| "unknown handle".to_string())?;

        // Clear the loop region — current iteration plays to end, then stops
        state.handle.set_loop_region(None::<kira::sound::Region>);
        state.remaining_loops = None;

        Ok(())
    }

    fn state(&self, handle: PlaybackHandle) -> PlaybackState {
        let mut handles = self.handles.borrow_mut();
        let Some(state) = handles.get_mut(&handle.0) else {
            return PlaybackState::Stopped;
        };

        // Track loop iterations for Times(n)
        if let Some(ref mut remaining) = state.remaining_loops {
            let pos = state.handle.position();
            // Position decreased → loop wrapped back to start
            if pos < state.last_position {
                *remaining = remaining.saturating_sub(1);
                if *remaining == 0 {
                    // All iterations done — clear loop so final iteration plays out
                    state.handle.set_loop_region(None::<kira::sound::Region>);
                    state.remaining_loops = None;
                }
            }
            state.last_position = pos;
        }

        match state.handle.state() {
            KiraPlaybackState::Playing
            | KiraPlaybackState::Pausing
            | KiraPlaybackState::Resuming
            | KiraPlaybackState::WaitingToResume
            | KiraPlaybackState::Paused => PlaybackState::Playing,

            KiraPlaybackState::Stopping | KiraPlaybackState::Stopped => PlaybackState::Stopped,
        }
    }

    fn position(&self, handle: PlaybackHandle) -> f64 {
        let handles = self.handles.borrow();
        handles
            .get(&handle.0)
            .map(|s| s.handle.position())
            .unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quercus_model::{CueId, Sound, Then};
    use std::fs;
    use std::path::Path;

    /// Generate a minimal WAV file (16-bit mono 44100Hz silence).
    fn write_silent_wav(path: &Path, duration_secs: f64) {
        let sample_rate: u32 = 44100;
        let bits_per_sample: u16 = 16;
        let num_channels: u16 = 1;
        let num_samples = (sample_rate as f64 * duration_secs) as u32;
        let data_size = num_samples * (bits_per_sample / 8) as u32 * num_channels as u32;
        let file_size = 36 + data_size;

        let mut buf = Vec::with_capacity(file_size as usize + 8);
        // RIFF header
        buf.extend_from_slice(b"RIFF");
        buf.extend_from_slice(&file_size.to_le_bytes());
        buf.extend_from_slice(b"WAVE");
        // fmt chunk
        buf.extend_from_slice(b"fmt ");
        buf.extend_from_slice(&16u32.to_le_bytes()); // chunk size
        buf.extend_from_slice(&1u16.to_le_bytes()); // PCM format
        buf.extend_from_slice(&num_channels.to_le_bytes());
        buf.extend_from_slice(&sample_rate.to_le_bytes());
        let byte_rate = sample_rate * num_channels as u32 * (bits_per_sample / 8) as u32;
        buf.extend_from_slice(&byte_rate.to_le_bytes());
        let block_align = num_channels * (bits_per_sample / 8);
        buf.extend_from_slice(&block_align.to_le_bytes());
        buf.extend_from_slice(&bits_per_sample.to_le_bytes());
        // data chunk
        buf.extend_from_slice(b"data");
        buf.extend_from_slice(&data_size.to_le_bytes());
        buf.resize(buf.len() + data_size as usize, 0); // silence

        fs::write(path, buf).unwrap();
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "quercus-audio-test-{}-{}",
            name,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("sounds")).unwrap();
        dir
    }

    /// Integration test: play a sound via kira and verify state transitions.
    /// Requires a real audio device — run with `cargo test -p quercus-audio -- --ignored`.
    #[test]
    #[ignore]
    fn play_and_state_polling() {
        let show_root = temp_dir("play");
        write_silent_wav(&show_root.join("sounds/test.wav"), 1.0);

        let playback = KiraPlayback::new(&show_root).expect("audio manager should initialize");

        let cue = Cue::new(CueId::new("1"), Then::WaitForGo)
            .with_sound(Sound::new("sounds/test.wav"));

        let handle = playback.play(&cue).expect("play should succeed");
        assert_eq!(playback.state(handle), PlaybackState::Playing);

        // Stop and verify
        playback.stop(handle).unwrap();
        // Give kira a moment to process the stop command
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(playback.state(handle), PlaybackState::Stopped);

        let _ = fs::remove_dir_all(show_root);
    }

    /// Integration test: fade out stops the sound after the fade duration.
    #[test]
    #[ignore]
    fn fade_out_transitions_to_stopped() {
        let show_root = temp_dir("fadeout");
        write_silent_wav(&show_root.join("sounds/test.wav"), 2.0);

        let playback = KiraPlayback::new(&show_root).expect("audio manager should initialize");

        let cue = Cue::new(CueId::new("1"), Then::WaitForGo)
            .with_sound(Sound::new("sounds/test.wav"));

        let handle = playback.play(&cue).unwrap();
        assert_eq!(playback.state(handle), PlaybackState::Playing);

        // Fade out over 100ms
        playback.fade_out(handle, 0.1).unwrap();

        // Wait for fade to complete
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(playback.state(handle), PlaybackState::Stopped);

        let _ = fs::remove_dir_all(show_root);
    }

    /// Integration test: exit_loop clears the loop region so playback finishes.
    #[test]
    #[ignore]
    fn exit_loop_allows_sound_to_finish() {
        let show_root = temp_dir("exitloop");
        // Short sound so the test doesn't take long
        write_silent_wav(&show_root.join("sounds/short.wav"), 0.2);

        let playback = KiraPlayback::new(&show_root).expect("audio manager should initialize");

        let cue = Cue::new(CueId::new("1"), Then::WaitForGo)
            .with_sound(Sound::new("sounds/short.wav"))
            .with_loop(LoopCount::Infinite);

        let handle = playback.play(&cue).unwrap();
        assert_eq!(playback.state(handle), PlaybackState::Playing);

        // Let it loop a bit
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(playback.state(handle), PlaybackState::Playing);

        // Exit loop — should finish current iteration then stop
        playback.exit_loop(handle).unwrap();

        // Wait for it to finish (0.2s sound + buffer)
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(playback.state(handle), PlaybackState::Stopped);

        let _ = fs::remove_dir_all(show_root);
    }

    /// Integration test: missing sound file returns an error, not a panic.
    #[test]
    #[ignore]
    fn play_missing_file_returns_error() {
        let show_root = temp_dir("missing");

        let playback = KiraPlayback::new(&show_root).expect("audio manager should initialize");

        let cue = Cue::new(CueId::new("1"), Then::WaitForGo)
            .with_sound(Sound::new("sounds/nonexistent.wav"));

        let result = playback.play(&cue);
        assert!(result.is_err());

        let _ = fs::remove_dir_all(show_root);
    }

    /// Unit test: volume conversion (no audio device needed).
    #[test]
    fn linear_to_db_conversions() {
        // Full volume = 0 dB
        let db = KiraPlayback::linear_to_db(1.0);
        assert!((db - 0.0).abs() < 0.01, "1.0 → 0 dB, got {}", db);

        // Half volume ≈ -6 dB
        let db = KiraPlayback::linear_to_db(0.5);
        assert!((db - (-6.02)).abs() < 0.1, "0.5 → ~-6 dB, got {}", db);

        // Zero volume → -60 dB floor
        let db = KiraPlayback::linear_to_db(0.0);
        assert_eq!(db, -60.0);

        // Negative → -60 dB floor
        let db = KiraPlayback::linear_to_db(-0.1);
        assert_eq!(db, -60.0);
    }
}
