//! Reading and writing the settings file.

use std::fs;
use std::io;
use std::path::PathBuf;

use gtk4::glib;

use crate::config::{Placement, Settings};

/// Usually `~/.config/desktop-widgets/config.toml`.
fn config_path() -> PathBuf {
    glib::user_config_dir()
        .join("desktop-widgets")
        .join("config.toml")
}

/// Understand both the current file format and the single-clock one.
fn parse(text: &str) -> Result<Settings, toml::de::Error> {
    match toml::from_str::<Settings>(text) {
        Ok(settings) => Ok(settings),
        // Not the new format: try the old one before giving up.
        Err(error) => toml::from_str::<Placement>(text)
            .map(Settings::with_first)
            .map_err(|_| error),
    }
}

/// Load the saved settings, or fall back to the defaults.
pub fn load() -> Settings {
    let path = config_path();

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            // A missing file is normal on the first run.
            if error.kind() != io::ErrorKind::NotFound {
                eprintln!("Could not read {}: {error}", path.display());
            }
            return Settings::default();
        }
    };

    match parse(&text) {
        Ok(mut settings) => {
            settings.remove_duplicate_ids();
            // With no widgets there would be nothing to right-click.
            if settings.widgets.is_empty() {
                return Settings::default();
            }
            settings
        }
        Err(error) => {
            eprintln!("Invalid settings in {}: {error}", path.display());
            // Keep a copy, because the next save replaces the file.
            if let Err(error) = fs::copy(&path, path.with_extension("toml.bak")) {
                eprintln!("Could not back up the settings: {error}");
            }
            Settings::default()
        }
    }
}

/// Save the settings without ever leaving a half-written file.
pub fn save(settings: &Settings) -> io::Result<()> {
    let path = config_path();

    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }

    let text = toml::to_string_pretty(settings).map_err(io::Error::other)?;

    // Write a temporary file first, then swap it into place.
    let temporary = path.with_extension("toml.tmp");
    fs::write(&temporary, text)?;
    fs::rename(&temporary, &path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_single_clock_file_still_loads() {
        let settings = parse("position = \"BottomRight\"\nmargin_x = 142\nmargin_y = 42\n").unwrap();
        assert_eq!(settings.widgets[0].placement.margin_x, 142);
    }

    #[test]
    fn removed_styles_open_as_digital() {
        for old in ["Minimal", "Stacked", "Binary"] {
            let text = format!(
                "[[widgets]]\nid = 1\ntemplate = \"{old}\"\nposition = \"TopLeft\"\nmargin_x = 9\nmargin_y = 9\n"
            );
            let settings = parse(&text).unwrap();
            assert_eq!(settings.widgets[0].template, crate::templt::clock::ClockTemplate::Digital);
        }
    }

    #[test]
    fn new_format_survives_a_round_trip() {
        let settings = Settings::default();
        let text = toml::to_string_pretty(&settings).unwrap();
        assert_eq!(parse(&text).unwrap(), settings);
    }
}