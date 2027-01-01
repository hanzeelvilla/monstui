use std::{fs, io::ErrorKind, path::PathBuf};

use color_eyre::{
    Result,
    eyre::{OptionExt, WrapErr},
};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
pub struct Config {
    /// Name of the flavor whose color is used as the theme
    pub theme: Option<String>,
}

fn path() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("", "", "monstui").ok_or_eyre("No home directory found")?;
    Ok(dirs.config_dir().join("config.toml"))
}

/// Reads the configuration, or the default one if there is no file yet
pub fn load() -> Result<Config> {
    let path = path()?;
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => return Err(e.into()),
    };
    toml::from_str(&text).wrap_err_with(|| format!("Invalid configuration: {}", path.display()))
}

pub fn save(config: &Config) -> Result<()> {
    let path = path()?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, toml::to_string(config)?)?;
    Ok(())
}
