use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::templt::clock::ClockTemplate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WidgetPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Where a widget sits: a screen corner plus the distance from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placement {
    pub position: WidgetPosition,
    pub margin_x: i32,
    pub margin_y: i32,
}

/// Settings that only the digital face uses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
// Any field missing from the file gets its default (`false`).
#[serde(default)]
pub struct DigitalOptions {
    pub hour12: bool,
    pub show_date: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    Clear,
    Dark,
    Light,
}

impl Theme {
    /// The theme the menu switches to next.
    pub fn next(self) -> Self {
        match self {
            Self::Clear => Self::Dark,
            Self::Dark => Self::Light,
            Self::Light => Self::Clear,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl TextSize {
    pub fn next(self) -> Self {
        match self {
            Self::Small => Self::Medium,
            Self::Medium => Self::Large,
            Self::Large => Self::Small,
        }
    }
}

/// How a widget looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub theme: Theme,
    pub size: TextSize,
}

/// Everything we remember about one widget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetConfig {
    pub id: u32,
    pub template: ClockTemplate,
    // `default` lets files saved before locking existed still load.
    #[serde(default)]
    pub locked: bool,
    #[serde(flatten)]
    pub digital: DigitalOptions,
    #[serde(flatten)]
    pub appearance: Appearance,
    // `flatten` writes these fields directly into the widget's table.
    #[serde(flatten)]
    pub placement: Placement,
}

/// The whole settings file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub widgets: Vec<WidgetConfig>,
}

impl Settings {
    /// Start from one placement: clock 1 there, clock 2 at the top right.
    pub fn with_first(placement: Placement) -> Self {
        let second = Placement {
            position: WidgetPosition::TopRight,
            margin_x: 30,
            margin_y: 30,
        };

        Self {
            widgets: vec![
                WidgetConfig { id: 1, template: ClockTemplate::Digital, locked: false, digital: DigitalOptions::default(), appearance: Appearance::default(), placement },
                WidgetConfig { id: 2, template: ClockTemplate::Digital, locked: false, digital: DigitalOptions::default(), appearance: Appearance::default(), placement: second },
            ],
        }
    }

    /// IDs must be unique, because saving finds a widget by its ID.
    pub fn remove_duplicate_ids(&mut self) {
        let mut seen = HashSet::new();
        self.widgets.retain(|widget| {
            let new = seen.insert(widget.id);
            if !new {
                eprintln!("Ignoring a second widget with id {}", widget.id);
            }
            new
        });
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::with_first(Placement {
            position: WidgetPosition::TopLeft,
            margin_x: 30,
            margin_y: 30,
        })
    }
}

impl Placement {
    /// Saved placement -> top-left coordinates on this screen.
    /// `free_x` and `free_y` are the screen size minus the widget size.
    pub fn coordinates(&self, free_x: f64, free_y: f64) -> (f64, f64) {
        use WidgetPosition::*;

        let margin_x = f64::from(self.margin_x);
        let margin_y = f64::from(self.margin_y);

        let x = match self.position {
            TopLeft | BottomLeft => margin_x,
            TopRight | BottomRight => free_x - margin_x,
        };
        let y = match self.position {
            TopLeft | TopRight => margin_y,
            BottomLeft | BottomRight => free_y - margin_y,
        };

        // Keep the widget on screen, even if the screen became smaller.
        (x.clamp(0.0, free_x.max(0.0)), y.clamp(0.0, free_y.max(0.0)))
    }

    /// Top-left coordinates -> placement relative to the nearest corner.
    pub fn from_coordinates(x: f64, y: f64, free_x: f64, free_y: f64) -> Self {
        use WidgetPosition::*;

        let right = x > free_x / 2.0;
        let bottom = y > free_y / 2.0;

        let position = match (right, bottom) {
            (false, false) => TopLeft,
            (true, false) => TopRight,
            (false, true) => BottomLeft,
            (true, true) => BottomRight,
        };

        Self {
            position,
            margin_x: (if right { free_x - x } else { x }).round() as i32,
            margin_y: (if bottom { free_y - y } else { y }).round() as i32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_then_restore_gives_the_same_point() {
        for (x, y) in [(0.0, 0.0), (1500.0, 40.0), (25.0, 800.0), (1400.0, 850.0)] {
            let saved = Placement::from_coordinates(x, y, 1572.0, 892.0);
            assert_eq!(saved.coordinates(1572.0, 892.0), (x, y));
        }
    }
}