use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WidgetPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Where a widget sits: a screen corner plus the distance from it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetConfig {
    pub position: WidgetPosition,
    pub margin_x: i32,
    pub margin_y: i32,
}

impl WidgetConfig {
    pub fn new() -> Self {
        Self {
            position: WidgetPosition::TopLeft,
            margin_x: 30,
            margin_y: 30,
        }
    }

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
            let saved = WidgetConfig::from_coordinates(x, y, 1572.0, 892.0);
            assert_eq!(saved.coordinates(1572.0, 892.0), (x, y));
        }
    }
}