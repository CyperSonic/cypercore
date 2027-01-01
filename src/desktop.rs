//! Everything that talks to Layer Shell or the display surface lives here.

use gtk4::prelude::*;
use gtk4::{cairo, ApplicationWindow};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

/// Turn an ordinary window into a screen-sized desktop surface.
/// Must be called before the window is shown.
pub fn setup_surface(window: &ApplicationWindow) {
    window.init_layer_shell();
    window.set_layer(Layer::Bottom);

    // Anchoring opposite edges stretches the surface between them.
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
    }

    window.set_keyboard_mode(KeyboardMode::None);

    // 0 = reserve no space, but stay out of space that panels reserve.
    window.set_exclusive_zone(0);
}

/// Accept the pointer over the whole surface, for the length of a drag.
/// Without this, Hyprland can end a drag on an empty workspace as soon as
/// the pointer leaves the input region.
pub fn accept_input_everywhere(window: &ApplicationWindow) {
    if let Some(surface) = window.surface() {
        // `None` means "no restriction".
        surface.set_input_region(None);
    }
}

/// Accept the pointer only over these rectangles (one per widget).
/// Clicks everywhere else pass through to whatever is underneath.
pub fn set_input_region(window: &ApplicationWindow, rects: &[cairo::RectangleInt]) {
    if let Some(surface) = window.surface() {
        let region = cairo::Region::create_rectangles(rects);
        surface.set_input_region(Some(&region));
    }
}