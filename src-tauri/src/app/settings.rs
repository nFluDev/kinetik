//! The only data Kinetik stores: a small JSON file in the app config directory.

use std::{fs, io, path::Path};

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::engine::Mode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Settings {
    pub show_menu_bar: bool,
    pub show_mini: bool,
    pub mode: Mode,
    pub theme: Theme,
    pub auto_update_check: bool,
    pub pinned: bool,
    pub mini_x: Option<f64>,
    pub mini_y: Option<f64>,
    /// Unix seconds of the last update check that got an answer.
    pub last_update_check: Option<u64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_menu_bar: true,
            show_mini: true,
            mode: Mode::Wpm,
            theme: Theme::System,
            auto_update_check: true,
            pinned: true,
            mini_x: None,
            mini_y: None,
            last_update_check: None,
        }
    }
}

impl Settings {
    /// Never fails: a missing or broken file, or a single bad value, falls
    /// back to the default for what cannot be read.
    pub fn load(path: &Path) -> Self {
        let stored: Map<String, Value> = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let default = Self::default();
        Self {
            show_menu_bar: field(&stored, "show_menu_bar", default.show_menu_bar),
            show_mini: field(&stored, "show_mini", default.show_mini),
            mode: field(&stored, "mode", default.mode),
            theme: field(&stored, "theme", default.theme),
            auto_update_check: field(&stored, "auto_update_check", default.auto_update_check),
            pinned: field(&stored, "pinned", default.pinned),
            mini_x: field(&stored, "mini_x", default.mini_x),
            mini_y: field(&stored, "mini_y", default.mini_y),
            last_update_check: field(&stored, "last_update_check", default.last_update_check),
        }
    }

    /// Writes beside the file and renames, so a crash cannot leave half a file.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temporary = path.with_extension("json.tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temporary, path)
    }
}

fn field<T: DeserializeOwned>(stored: &Map<String, Value>, name: &str, default: T) -> T {
    stored
        .get(name)
        .and_then(|value| T::deserialize(value).ok())
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A fresh directory per test, removed when dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("kinetik-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn file(&self, contents: &str) -> PathBuf {
            let path = self.0.join("settings.json");
            fs::write(&path, contents).unwrap();
            path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = TempDir::new("missing");
        assert_eq!(
            Settings::load(&dir.0.join("none.json")),
            Settings::default()
        );
    }

    #[test]
    fn corrupt_file_gives_defaults() {
        let dir = TempDir::new("corrupt");
        for contents in ["", "{\"mode\": \"kps\"", "[1,2]", "null"] {
            assert_eq!(Settings::load(&dir.file(contents)), Settings::default());
        }
    }

    #[test]
    fn a_bad_value_only_loses_itself() {
        let dir = TempDir::new("partial");
        let path = dir.file(r#"{"mode":"kps","theme":"purple","pinned":3,"extra":1}"#);
        let expected = Settings {
            mode: Mode::Kps,
            ..Settings::default()
        };
        assert_eq!(Settings::load(&path), expected);
    }

    #[test]
    fn saved_settings_load_back() {
        let dir = TempDir::new("roundtrip");
        // The directory does not exist yet on first launch.
        let path = dir.0.join("new").join("settings.json");
        let settings = Settings {
            show_menu_bar: false,
            show_mini: false,
            mode: Mode::Kps,
            theme: Theme::Dark,
            auto_update_check: false,
            pinned: false,
            mini_x: Some(12.5),
            mini_y: Some(-3.0),
            last_update_check: Some(1_800_000_000),
        };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), settings);
    }
}
