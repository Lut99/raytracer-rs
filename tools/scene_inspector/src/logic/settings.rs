//  SETTINGS.rs
//    by Lut99
//
//  Description:
//!   A file for saving & restoring persistent, non-scene file state.
//

use std::collections::HashMap;
use std::fs::File;
use std::io::{ErrorKind, Read as _};
use std::path::PathBuf;

use error_trace::ErrorTrace as _;
use log::{debug, error, info, warn};
use serde::{Deserialize, Serialize};
use thiserror::Error;


/***** ERRORS *****/
/// Defines errors related to [`Settings`].
#[derive(Debug, Error)]
pub enum Error {
    // Reading
    #[error("Failed to get current directory")]
    CurrentDir(#[source] std::io::Error),
    #[error("Failed to open file {path:?}")]
    FileOpen {
        path: PathBuf,
        #[source]
        err:  std::io::Error,
    },
    #[error("Failed to parse file {path:?} as Settings TOML")]
    FileParse {
        path: PathBuf,
        #[source]
        err:  toml::de::Error,
    },
    #[error("Failed to read from file {path:?}")]
    FileRead {
        path: PathBuf,
        #[source]
        err:  std::io::Error,
    },
    #[error("Given file {path:?} not found")]
    GivenFileNotFound { path: PathBuf },

    // Writing
    #[error("Failed to write to file {path:?}")]
    FileWrite {
        path: PathBuf,
        #[source]
        err:  std::io::Error,
    },
    #[error("Failed to serialize Settings to TOML")]
    Serialize(#[source] toml::ser::Error),
}





/***** AUXILLARY *****/
/// Wrapper around Settings that will only yield settings relevant to a specific scene.
pub struct SettingsViewer {
    settings: Settings,
    path:     PathBuf,
}

// Viewer
impl SettingsViewer {
    /// Returns a [`View`] for the internal settings.
    pub fn view(&self) -> View<'_> { View { scene: self.settings.scenes.get(&self.path).unwrap() } }

    /// Returns a [`ViewMut`] for the internal settings.
    pub fn view_mut(&mut self) -> ViewMut<'_> { ViewMut { scene: self.settings.scenes.get_mut(&self.path).unwrap() } }
}



/// View returned by a [`Viewer`] to have an equivalent of [`Settings`] but scoped to a specific
/// scene.
pub struct View<'a> {
    /// The scene's settings.
    pub scene: &'a SceneSettings,
}



/// Mutable view returned by a [`Viewer`] to have an equivalent of [`Settings`] but scoped to a
/// specific scene.
pub struct ViewMut<'a> {
    /// The scene's settings.
    pub scene: &'a mut SceneSettings,
}





/***** LIBRARY *****/
/// Collects state of the scene inspector that is not related to a scene file but should still
/// persist.
#[derive(Deserialize, Serialize)]
pub struct Settings {
    /// The path where the file came from
    #[serde(skip)]
    pub path: Option<PathBuf>,

    /// A map for the per-scene settings.
    pub scenes: HashMap<PathBuf, SceneSettings>,
}

// Constructors
impl Default for Settings {
    #[inline(always)]
    fn default() -> Self { Self::new() }
}
impl Settings {
    /// Constructor for the Settings that initializes it with default settings.
    #[inline(always)]
    pub fn new() -> Self { Self { path: None, scenes: HashMap::new() } }
}

// Destructors
impl Drop for Settings {
    fn drop(&mut self) {
        // Attempt to save us to the target file, if any
        if let Err(err) = self.to_path() {
            error!(target: "Settings::drop", "{}", err.trace());
        }
    }
}
impl Settings {
    /// Drops the Settings without writing it to disk.
    #[inline]
    pub fn discard(mut self) {
        // Will not write anymore, cannot fail
        debug!(target: "Settings::discard", "Discarded changes to settings file{}", if let Some(path) = &self.path { format!(" {path:?}") } else { String::new() });
        self.path = None;
        drop(self);
    }
}

// Settings
impl Settings {
    /// Turns this Settings into a [`SettingsView`], allowing one to focus on only a specific
    /// scene.
    ///
    /// # Arguments
    /// - `path`: The [`PathBuf`]-like to focus on.
    ///
    /// # Returns
    /// A [`SettingsViewer`] that can henceforth be used to view.
    #[inline(always)]
    pub fn into_viewer(self, path: impl Into<PathBuf>) -> SettingsViewer {
        #[inline]
        fn _into_viewer(mut settings: Settings, path: PathBuf) -> SettingsViewer {
            if !settings.scenes.contains_key(&path) {
                settings.scenes.insert(path.clone(), SceneSettings::default());
            }
            SettingsViewer { settings, path }
        }

        _into_viewer(self, path.into())
    }
}

// Persistent state - reading
impl Settings {
    /// Attempts to load the settings file from an (optional) given path, or else the default
    /// locations if that failed.
    ///
    /// Default locations are (in order of trying):
    /// - Current working directory; or
    /// - [`dirs::config_local_dir()]` (if any exists for your OS).
    ///
    /// # Arguments
    /// - `path`: The path to load  the settings from (if any). Just tries the default directories
    ///   if none is given.
    ///
    /// # Returns
    /// A new Settings loaded from disk. If none was found, a [`Settings::default()`] is returned
    /// instead.
    ///
    /// # Errors
    /// This function fails if a path was given but we couldn't find it; we found a file at any of
    /// the possible paths but failed to open it or failed to parse it as appropriate TOML.
    #[inline(always)]
    pub fn from_path_or_any_default(path: Option<impl Into<PathBuf>>) -> Result<Self, Error> {
        fn _from_path_or_any_default(path: Option<PathBuf>) -> Result<Settings, Error> {
            // Try the given path
            if let Some(path) = path {
                return Settings::from_path(&path)?.ok_or_else(|| Error::GivenFileNotFound { path });
            }

            // Else, try the CWD...
            let cwd = std::env::current_dir().map_err(Error::CurrentDir)?;
            let cwd = cwd.join("config.toml");
            if let Some(this) = Settings::from_path(cwd)? {
                return Ok(this);
            }

            // ...and the config one
            if let Some(config) = dirs::config_local_dir() {
                let config = config.join("scene_inspector").join("config.toml");
                if let Some(this) = Settings::from_path(config)? {
                    return Ok(this);
                }
            }

            // Else, just default
            warn!(target: "Settings::from_path_or_any_default", "No settings file found, using default");
            println!("{}", toml::to_string_pretty(&Settings::default()).unwrap());
            Ok(Settings::default())
        }

        _from_path_or_any_default(path.map(Into::into))
    }

    /// Attempts to load the settings from a given path.
    ///
    /// # Arguments
    /// - `path`: The path to load  the settings from.
    ///
    /// # Returns
    /// A new Settings, or [`None`] if there was no such file.
    ///
    /// # Errors
    /// This function fails if found a file at `path` but failed to open it or failed to parse it
    /// as appropriate TOML.
    #[inline(always)]
    pub fn from_path(path: impl Into<PathBuf>) -> Result<Option<Self>, Error> {
        fn _from_path(path: PathBuf) -> Result<Option<Settings>, Error> {
            // Attempt to open the file
            debug!(target: "Settings::from_path", "Attempting to open {path:?}");
            let mut handle = match File::open(&path) {
                Ok(handle) => handle,
                Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
                Err(err) => return Err(Error::FileOpen { path, err }),
            };

            // Read it to bytes
            let mut buf = Vec::new();
            if let Err(err) = handle.read_to_end(&mut buf) {
                return Err(Error::FileRead { path, err });
            }
            drop(handle);

            // Attempt to read it using `toml`
            match toml::from_slice::<Settings>(&buf) {
                Ok(mut this) => {
                    info!(target: "Settings::from_path", "Loaded settings file {path:?}");
                    this.path = Some(path);
                    Ok(Some(this))
                },
                Err(err) => Err(Error::FileParse { path, err }),
            }
        }

        _from_path(path.into())
    }
}

// Persistent state - writing
impl Settings {
    /// Attempt to store this Settings to disk.
    ///
    /// If [`Settings::path`] is set, it will attempt to serialize Settings and write to that
    /// location. Else, if it is empty, nothing is done.
    ///
    /// # Errors
    /// This function can error if, if [`Settings::path`] was set, we failed to serialize to TOML
    /// or we failed to write to that path.
    pub fn to_path(&self) -> Result<(), Error> {
        // Attempt to save us to the target file, if any
        if let Some(path) = &self.path {
            // Attempt to serialize us
            let sself: String = toml::to_string_pretty(self).map_err(Error::Serialize)?;
            // Attempt to write
            if let Err(err) = std::fs::write(path, sself.as_bytes()) {
                return Err(Error::FileWrite { path: path.into(), err });
            }
            info!(target: "Settings::to_path", "Saved settings file to {path:?}");
        }
        Ok(())
    }
}



/// Collects per-scene persistent state that is not the in the scene file.
#[derive(Deserialize, Serialize)]
pub struct SceneSettings {
    /// The camera speed for this scene.
    pub cam_speed: f64,
}

// Constructors
impl Default for SceneSettings {
    #[inline(always)]
    fn default() -> Self { Self::new() }
}
impl SceneSettings {
    /// Constructor for the SceneSettings that initializes it with default settings.
    #[inline(always)]
    pub fn new() -> Self { Self { cam_speed: 5.0 } }
}
