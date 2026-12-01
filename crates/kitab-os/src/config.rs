// SPDX-License-Identifier: AGPL-3.0-or-later

//! Configuration locations and restart-only overrides for library files.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const PATHS_TEMPLATE: &str =
    "{\n  \"library\": null,\n  \"covers\": null,\n  \"trusted_certs\": null\n}\n";

/// Installed Unix builds use XDG_CONFIG_HOME (default ~/.config).
/// Portable builds and other platforms keep the existing data location.
pub fn config_dir() -> Option<PathBuf> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(dir) = super::portable_dir() {
            return Some(dir.join("data"));
        }
        let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
        let home = std::env::var_os("HOME").map(PathBuf::from);
        config_base(xdg.as_deref(), home.as_deref()).map(|base| base.join("kitab"))
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    super::data_dir()
}

#[cfg(any(test, all(unix, not(target_os = "macos"))))]
fn config_base(xdg: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    xdg.filter(|p| p.is_absolute())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|p| p.join(".config")))
}

/// Use the previous location until the user has a copy in the config folder.
/// Errors other than a missing file leave the configured file authoritative.
pub fn readable_config_file(name: &str) -> Option<PathBuf> {
    let path = config_dir()?.join(name);
    if path
        .metadata()
        .is_err_and(|e| e.kind() == ErrorKind::NotFound)
    {
        return super::data_dir().map(|d| d.join(name)).or(Some(path));
    }
    Some(path)
}

#[derive(Default)]
pub struct FilePaths {
    pub library: Option<PathBuf>,
    pub covers: Option<PathBuf>,
    pub trusted_certs: Option<PathBuf>,
}

impl FilePaths {
    fn from_json(text: &str, data: Option<&Path>) -> Result<Self, String> {
        let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let fields = json.as_object().ok_or("expected a JSON object")?;
        let path = |key, default| match fields.get(key) {
            None | Some(serde_json::Value::Null) => Ok(data.map(|d| d.join(default))),
            Some(serde_json::Value::String(value)) if Path::new(value).is_absolute() => {
                Ok(Some(PathBuf::from(value)))
            }
            _ => Err(format!("{key} must be an absolute path or null")),
        };
        Ok(Self {
            library: path("library", "library.sqlite3")?,
            covers: path("covers", "covers")?,
            trusted_certs: path("trusted_certs", "trusted-certs")?,
        })
    }

    fn load() -> Self {
        let data = super::data_dir();
        if let Some(dir) = config_dir() {
            let path = dir.join("paths.json");
            match std::fs::read_to_string(&path) {
                Ok(text) => match Self::from_json(&text, data.as_deref()) {
                    Ok(paths) => return paths,
                    Err(error) => eprintln!("Kitab: {}: {error}", path.display()),
                },
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    let write = || {
                        std::fs::create_dir_all(&dir)?;
                        std::fs::OpenOptions::new()
                            .write(true)
                            .create_new(true)
                            .open(&path)?
                            .write_all(PATHS_TEMPLATE.as_bytes())
                    };
                    if let Err(error) = write()
                        && error.kind() != ErrorKind::AlreadyExists
                    {
                        eprintln!("Kitab: {}: {error}", path.display());
                    }
                }
                Err(error) => eprintln!("Kitab: {}: {error}", path.display()),
            }
        }
        Self::from_json(PATHS_TEMPLATE, data.as_deref()).unwrap_or_default()
    }
}

pub fn file_paths() -> &'static FilePaths {
    static PATHS: OnceLock<FilePaths> = OnceLock::new();
    PATHS.get_or_init(FilePaths::load)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_home_uses_absolute_xdg_or_home() {
        let temp = std::env::temp_dir();
        assert_eq!(config_base(Some(&temp), None), Some(temp.clone()));
        assert_eq!(
            config_base(Some(Path::new("relative")), Some(&temp)),
            Some(temp.join(".config"))
        );
        assert_eq!(config_base(Some(Path::new("")), None), None);
    }

    #[test]
    fn file_paths_allow_only_absolute_overrides_and_keep_defaults_for_omitted_keys() {
        let temp = std::env::temp_dir();
        let other = temp.join("custom.sqlite3");
        let text = serde_json::json!({"library": other, "covers": null}).to_string();
        let paths = FilePaths::from_json(&text, Some(&temp)).unwrap();
        assert_eq!(paths.library, Some(other));
        assert_eq!(paths.covers, Some(temp.join("covers")));
        assert_eq!(paths.trusted_certs, Some(temp.join("trusted-certs")));
        assert!(FilePaths::from_json(r#"{"library":"relative"}"#, Some(&temp)).is_err());
    }
}
