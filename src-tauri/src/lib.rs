use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{Emitter, Manager};

use quercus_audio::KiraPlayback;
use quercus_engine::CueEngine;
use quercus_model::CueId;
use quercus_show::ShowFile;

/// Shared application state, managed by Tauri.
pub struct AppState {
    pub engine: Mutex<Option<CueEngine>>,
    pub show: Mutex<Option<ShowFile>>,
}

// ── Helper: map ShowError to String for Tauri ──

fn show_err(e: quercus_show::ShowError) -> String {
    e.to_string()
}

// ── Engine control commands ──

#[tauri::command]
fn go(state: tauri::State<AppState>) -> Result<(), String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    let engine = engine.as_mut().ok_or("no show loaded")?;
    engine.go();
    Ok(())
}

#[tauri::command]
fn panic(state: tauri::State<AppState>) -> Result<(), String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    let engine = engine.as_mut().ok_or("no show loaded")?;
    engine.panic();
    Ok(())
}

#[tauri::command]
fn skip(state: tauri::State<AppState>) -> Result<(), String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    let engine = engine.as_mut().ok_or("no show loaded")?;
    engine.skip();
    Ok(())
}

#[tauri::command]
fn lock(state: tauri::State<AppState>) -> Result<(), String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    let engine = engine.as_mut().ok_or("no show loaded")?;
    engine.lock();
    Ok(())
}

#[tauri::command]
fn unlock(state: tauri::State<AppState>) -> Result<(), String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    let engine = engine.as_mut().ok_or("no show loaded")?;
    engine.unlock();
    Ok(())
}

#[tauri::command]
fn exit_loop(state: tauri::State<AppState>, cue_id: String) -> Result<(), String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    let engine = engine.as_mut().ok_or("no show loaded")?;
    engine.exit_loop(&CueId::new(cue_id));
    Ok(())
}

// ── Show file commands ──

#[derive(Serialize, Clone)]
struct ShowInfo {
    path: String,
}

#[tauri::command]
fn create_show(state: tauri::State<AppState>, path: String) -> Result<ShowInfo, String> {
    let show = ShowFile::create(&path).map_err(show_err)?;
    let cue_list = show.load().map_err(show_err)?;
    let playback = KiraPlayback::new(&path)?;
    let engine = CueEngine::new(cue_list, Box::new(playback));

    *state.engine.lock().map_err(|e| e.to_string())? = Some(engine);
    *state.show.lock().map_err(|e| e.to_string())? = Some(show);

    Ok(ShowInfo { path })
}

#[tauri::command]
fn load_show(state: tauri::State<AppState>, path: String) -> Result<ShowInfo, String> {
    let show = ShowFile::open(&path).map_err(show_err)?;
    let cue_list = show.load().map_err(show_err)?;
    let show_root = show.root().to_string_lossy().into_owned();
    let playback = KiraPlayback::new(&show_root)?;
    let engine = CueEngine::new(cue_list, Box::new(playback));

    *state.engine.lock().map_err(|e| e.to_string())? = Some(engine);
    *state.show.lock().map_err(|e| e.to_string())? = Some(show);

    Ok(ShowInfo { path })
}

#[tauri::command]
fn save_show(state: tauri::State<AppState>) -> Result<(), String> {
    let show_guard = state.show.lock().map_err(|e| e.to_string())?;
    let show = show_guard.as_ref().ok_or("no show loaded")?;

    // Load current cue list from the engine's state isn't possible directly,
    // so we save the cue list that was loaded. For now, re-read from engine's
    // initial state. In a full implementation, the engine would expose its cue list.
    // For MVP: re-save the show.json from the show file's existing data.
    let cue_list = show.load().map_err(show_err)?;
    show.save(&cue_list).map_err(show_err)?;
    Ok(())
}

#[tauri::command]
fn import_sound(state: tauri::State<AppState>, external_path: String) -> Result<String, String> {
    let show_guard = state.show.lock().map_err(|e| e.to_string())?;
    let show = show_guard.as_ref().ok_or("no show loaded")?;
    let sound = show.import_sound(&external_path).map_err(show_err)?;
    Ok(sound.path().to_string())
}

#[tauri::command]
fn import_to_library(state: tauri::State<AppState>, external_path: String) -> Result<String, String> {
    let show_guard = state.show.lock().map_err(|e| e.to_string())?;
    let show = show_guard.as_ref().ok_or("no show loaded")?;
    show.import_to_library(&external_path).map_err(show_err)
}

#[tauri::command]
fn list_library(state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    let show_guard = state.show.lock().map_err(|e| e.to_string())?;
    let show = show_guard.as_ref().ok_or("no show loaded")?;
    show.library().map_err(show_err)
}

pub fn run() {
    let app_state = AppState {
        engine: Mutex::new(None),
        show: Mutex::new(None),
    };

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            go,
            panic,
            skip,
            lock,
            unlock,
            exit_loop,
            create_show,
            load_show,
            save_show,
            import_sound,
            import_to_library,
            list_library,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let tick_interval = Duration::from_millis(33); // ~30Hz
                let mut last_tick = Instant::now();
                loop {
                    std::thread::sleep(tick_interval);
                    let now = Instant::now();
                    let elapsed = now.duration_since(last_tick).as_secs_f64();
                    last_tick = now;

                    let state = handle.state::<AppState>();
                    let mut engine_guard = state.engine.lock().unwrap();
                    if let Some(engine) = engine_guard.as_mut() {
                        engine.tick(elapsed);
                        let snapshot = engine.snapshot();
                        drop(engine_guard);
                        let _ = handle.emit("engine-state", snapshot);
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
