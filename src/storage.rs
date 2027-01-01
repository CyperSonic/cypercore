//! Reading and writing the settings file.

use std::fs;
use std::io;
use std::path::PathBuf;

use gtk4::glib;

use crate::config::WidgetConfig;

/// Usually `~/.config/desktop-widgets/config.toml`.
fn config_path() -> PathBuf {
    glib::user_config_dir()
        .join("desktop-widgets")
        .join("config.toml")
}

/// Load the saved settings, or fall back to the defaults.
pub fn load() -> WidgetConfig {
    let path = config_path();

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            // A missing file is normal on the first run.
            if error.kind() != io::ErrorKind::NotFound {
                eprintln!("Could not read {}: {error}", path.display());
            }
            return WidgetConfig::new();
        }
    };

    match toml::from_str(&text) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Invalid settings in {}: {error}", path.display());
            // Keep a copy, because the next save replaces the file.
            if let Err(error) = fs::copy(&path, path.with_extension("toml.bak")) {
                eprintln!("Could not back up the settings: {error}");
            }
            WidgetConfig::new()
        }
    }
}

/// Save the settings without ever leaving a half-written file.
pub fn save(config: &WidgetConfig) -> io::Result<()> {
    let path = config_path();

    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }

    let text = toml::to_string_pretty(config).map_err(io::Error::other)?;

    // Write a temporary file first, then swap it into place.
    let temporary = path.with_extension("toml.tmp");
    fs::write(&temporary, text)?;
    fs::rename(&temporary, &path)
}