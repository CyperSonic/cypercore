
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone)]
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
}
