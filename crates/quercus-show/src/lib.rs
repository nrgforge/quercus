use quercus_model::{CueList, Sound};
use std::fs;
use std::path::{Path, PathBuf};

/// A Quercus show file — a directory bundle containing cue data,
/// referenced sounds, and a sound library (ADR-004, invariant #4).
///
/// Structure:
/// ```text
/// my-show.quercus/
///   show.json          # Serialized cue list
///   sounds/            # Audio files referenced by cues
///   library/           # Sound library (curated but unplaced)
/// ```
pub struct ShowFile {
    root: PathBuf,
}

/// Errors from show file operations.
#[derive(Debug)]
pub enum ShowError {
    Io(std::io::Error),
    Json(serde_json::Error),
    NotFound(String),
}

impl From<std::io::Error> for ShowError {
    fn from(e: std::io::Error) -> Self {
        ShowError::Io(e)
    }
}

impl From<serde_json::Error> for ShowError {
    fn from(e: serde_json::Error) -> Self {
        ShowError::Json(e)
    }
}

impl std::fmt::Display for ShowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShowError::Io(e) => write!(f, "I/O error: {}", e),
            ShowError::Json(e) => write!(f, "JSON error: {}", e),
            ShowError::NotFound(msg) => write!(f, "not found: {}", msg),
        }
    }
}

impl ShowFile {
    /// Create a new show file at the given path.
    /// Initializes the directory structure: show.json, sounds/, library/.
    pub fn create(root: impl Into<PathBuf>) -> Result<Self, ShowError> {
        let root = root.into();
        fs::create_dir_all(root.join("sounds"))?;
        fs::create_dir_all(root.join("library"))?;

        let empty_list = CueList::new(vec![]);
        let json = serde_json::to_string_pretty(&empty_list)?;
        fs::write(root.join("show.json"), json)?;

        Ok(Self { root })
    }

    /// Open an existing show file at the given path.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, ShowError> {
        let root = root.into();
        if !root.join("show.json").exists() {
            return Err(ShowError::NotFound(format!(
                "no show.json in {}",
                root.display()
            )));
        }
        Ok(Self { root })
    }

    /// The root directory of this show file.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Save a cue list to show.json.
    pub fn save(&self, cue_list: &CueList) -> Result<(), ShowError> {
        let json = serde_json::to_string_pretty(cue_list)?;
        fs::write(self.root.join("show.json"), json)?;
        Ok(())
    }

    /// Load the cue list from show.json.
    pub fn load(&self) -> Result<CueList, ShowError> {
        let json = fs::read_to_string(self.root.join("show.json"))?;
        let cue_list: CueList = serde_json::from_str(&json)?;
        Ok(cue_list)
    }

    /// Import an external audio file into the show's sounds/ directory.
    /// Returns a Sound reference with a relative path within the show.
    /// The file is copied, not moved — the original is left intact (invariant #4).
    pub fn import_sound(&self, external_path: impl AsRef<Path>) -> Result<Sound, ShowError> {
        let external = external_path.as_ref();
        let filename = external
            .file_name()
            .ok_or_else(|| ShowError::NotFound("no filename".into()))?;

        let dest = self.root.join("sounds").join(filename);
        fs::copy(external, &dest)?;

        let relative = format!("sounds/{}", filename.to_string_lossy());
        Ok(Sound::new(relative))
    }

    /// Import an external audio file into the sound library.
    /// Library files are curated but not placed in any cue.
    pub fn import_to_library(&self, external_path: impl AsRef<Path>) -> Result<String, ShowError> {
        let external = external_path.as_ref();
        let filename = external
            .file_name()
            .ok_or_else(|| ShowError::NotFound("no filename".into()))?;

        let dest = self.root.join("library").join(filename);
        fs::copy(external, &dest)?;

        Ok(filename.to_string_lossy().into_owned())
    }

    /// List all files in the sound library.
    pub fn library(&self) -> Result<Vec<String>, ShowError> {
        let library_dir = self.root.join("library");
        let mut entries = Vec::new();
        for entry in fs::read_dir(library_dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    entries.push(name.to_string());
                }
            }
        }
        entries.sort();
        Ok(entries)
    }

    /// Resolve a Sound reference to a full filesystem path.
    pub fn resolve_sound(&self, sound: &Sound) -> PathBuf {
        self.root.join(sound.path())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quercus_model::{Cue, CueId, Then};
    use std::fs;

    /// Helper: create a temporary directory for test show files.
    fn temp_show_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("quercus-test-{}-{}", name, std::process::id()));
        // Clean up from any prior run
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    /// Scenario: Importing a sound copies it into the show file
    /// Given a show file at `my-show.quercus/` and an external audio file
    /// When the designer imports the file
    /// Then the file is copied into sounds/ and a Sound reference is returned
    #[test]
    fn import_copies_sound_into_show() {
        let show_dir = temp_show_dir("import");
        let show = ShowFile::create(show_dir.join("my-show.quercus")).unwrap();

        // Create a fake external audio file
        let external_dir = temp_show_dir("external");
        fs::create_dir_all(&external_dir).unwrap();
        let external_file = external_dir.join("thunder.wav");
        fs::write(&external_file, b"fake audio data").unwrap();

        // Import it
        let sound = show.import_sound(&external_file).unwrap();
        assert_eq!(sound.path(), "sounds/thunder.wav");

        // The file exists in the show's sounds/ directory
        let bundled = show.resolve_sound(&sound);
        assert!(bundled.exists());
        assert_eq!(fs::read(&bundled).unwrap(), b"fake audio data");

        // The original file is still there (copy, not move)
        assert!(external_file.exists());

        // A cue can reference this sound
        let cue = Cue::new(CueId::new("1"), Then::WaitForGo)
            .with_sound(sound);
        assert_eq!(cue.sound.as_ref().unwrap().path(), "sounds/thunder.wav");

        // Cleanup
        let _ = fs::remove_dir_all(show_dir);
        let _ = fs::remove_dir_all(external_dir);
    }

    /// Scenario: Show file works on a different machine
    /// Given a show file created on Machine A containing cues referencing sounds
    /// When the show file directory is copied to Machine B and opened
    /// Then all cues play correctly with no missing file errors (invariant #4)
    #[test]
    fn show_file_roundtrip_portability() {
        let machine_a = temp_show_dir("machine-a");
        let machine_b = temp_show_dir("machine-b");

        // Machine A: create show, import sound, save cue list
        let show_a = ShowFile::create(machine_a.join("my-show.quercus")).unwrap();
        let external_dir = temp_show_dir("roundtrip-ext");
        fs::create_dir_all(&external_dir).unwrap();
        fs::write(external_dir.join("rain.wav"), b"rain audio").unwrap();

        let sound = show_a.import_sound(external_dir.join("rain.wav")).unwrap();
        let cue_list = CueList::new(vec![
            Cue::new(CueId::new("1"), Then::WaitForGo).with_sound(sound),
            Cue::new(CueId::new("2"), Then::PlayNext),
        ]);
        show_a.save(&cue_list).unwrap();

        // "Copy to Machine B" — copy the entire directory
        copy_dir_recursive(
            &machine_a.join("my-show.quercus"),
            &machine_b.join("my-show.quercus"),
        );

        // Machine B: open show, load cue list, verify sounds resolve
        let show_b = ShowFile::open(machine_b.join("my-show.quercus")).unwrap();
        let loaded = show_b.load().unwrap();

        assert_eq!(loaded, cue_list);
        assert_eq!(loaded.len(), 2);

        // Sound reference resolves to an existing file on Machine B
        let cue_1 = loaded.get(0).unwrap();
        let sound_ref = cue_1.sound.as_ref().unwrap();
        let resolved = show_b.resolve_sound(sound_ref);
        assert!(resolved.exists());
        assert_eq!(fs::read(&resolved).unwrap(), b"rain audio");

        // Cleanup
        let _ = fs::remove_dir_all(machine_a);
        let _ = fs::remove_dir_all(machine_b);
        let _ = fs::remove_dir_all(external_dir);
    }

    /// Scenario: Sound library files are bundled in the show file
    /// Given a show file with sounds in the sound library
    /// When the show file is copied to another machine
    /// Then the sound library files are present and available
    #[test]
    fn sound_library_bundled_in_show() {
        let dir_a = temp_show_dir("lib-a");
        let dir_b = temp_show_dir("lib-b");

        let show = ShowFile::create(dir_a.join("my-show.quercus")).unwrap();

        // Create fake library sounds
        let ext_dir = temp_show_dir("lib-ext");
        fs::create_dir_all(&ext_dir).unwrap();
        fs::write(ext_dir.join("ambient.wav"), b"ambient audio").unwrap();
        fs::write(ext_dir.join("birds.wav"), b"birds audio").unwrap();

        // Import to library
        show.import_to_library(ext_dir.join("ambient.wav")).unwrap();
        show.import_to_library(ext_dir.join("birds.wav")).unwrap();

        // Library lists both files
        let library = show.library().unwrap();
        assert_eq!(library, vec!["ambient.wav", "birds.wav"]);

        // "Copy to another machine"
        copy_dir_recursive(
            &dir_a.join("my-show.quercus"),
            &dir_b.join("my-show.quercus"),
        );

        // Open on "Machine B" — library files are present
        let show_b = ShowFile::open(dir_b.join("my-show.quercus")).unwrap();
        let library_b = show_b.library().unwrap();
        assert_eq!(library_b, vec!["ambient.wav", "birds.wav"]);

        // Verify file contents survived the copy
        let ambient = dir_b.join("my-show.quercus/library/ambient.wav");
        assert_eq!(fs::read(ambient).unwrap(), b"ambient audio");

        // Cleanup
        let _ = fs::remove_dir_all(dir_a);
        let _ = fs::remove_dir_all(dir_b);
        let _ = fs::remove_dir_all(ext_dir);
    }

    /// Helper: recursively copy a directory.
    fn copy_dir_recursive(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).unwrap();
        for entry in fs::read_dir(src).unwrap() {
            let entry = entry.unwrap();
            let dest_path = dst.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_dir_recursive(&entry.path(), &dest_path);
            } else {
                fs::copy(entry.path(), dest_path).unwrap();
            }
        }
    }
}
