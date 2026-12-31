
use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{ApplicationWindow, Box as GtkBox, GestureDrag};

use gtk4_layer_shell::{Edge, LayerShell};

use crate::config::WidgetPosition;

pub fn enable_dragging(
    window: &ApplicationWindow,
    widget: &GtkBox,
    position: WidgetPosition,
    _margin_x: i32,
    _margin_y: i32,
) {
    let start_x = Rc::new(Cell::new(0));
    let start_y = Rc::new(Cell::new(0));

    let gesture = GestureDrag::new();

    let (horizontal_edge, vertical_edge) = match position {
        WidgetPosition::TopLeft => (Edge::Left, Edge::Top),
        WidgetPosition::TopRight => (Edge::Right, Edge::Top),
        WidgetPosition::BottomLeft => (Edge::Left, Edge::Bottom),
        WidgetPosition::BottomRight => (Edge::Right, Edge::Bottom),
    };

    let horizontal_direction = match position {
        WidgetPosition::TopRight | WidgetPosition::BottomRight => -1.0,
        _ => 1.0,
    };

    let vertical_direction = match position {
        WidgetPosition::BottomLeft | WidgetPosition::BottomRight => -1.0,
        _ => 1.0,
    };

    // Capture starting margins.
    let window_begin = window.clone();
    let start_x_begin = start_x.clone();
    let start_y_begin = start_y.clone();
    let widget_begin = widget.clone();

    gesture.connect_drag_begin(move |_, _, _| {
        start_x_begin.set(window_begin.margin(horizontal_edge));
        start_y_begin.set(window_begin.margin(vertical_edge));

        widget_begin.add_css_class("dragging");
    });

    // Direct position updates.
    let window_update = window.clone();
    let start_x_update = start_x.clone();
    let start_y_update = start_y.clone();

    gesture.connect_drag_update(move |_, offset_x, offset_y| {
        let new_x = (
            start_x_update.get() as f64
                + offset_x * horizontal_direction
        )
        .round()
        .max(0.0) as i32;

        let new_y = (
            start_y_update.get() as f64
                + offset_y * vertical_direction
        )
        .round()
        .max(0.0) as i32;

        window_update.set_margin(horizontal_edge, new_x);
        window_update.set_margin(vertical_edge, new_y);
    });

    // Apply final position on release.
    let window_end = window.clone();
    let start_x_end = start_x.clone();
    let start_y_end = start_y.clone();
    let widget_end = widget.clone();

    gesture.connect_drag_end(move |_, offset_x, offset_y| {
        let final_x = (
            start_x_end.get() as f64
                + offset_x * horizontal_direction
        )
        .round()
        .max(0.0) as i32;

        let final_y = (
            start_y_end.get() as f64
                + offset_y * vertical_direction
        )
        .round()
        .max(0.0) as i32;

        window_end.set_margin(horizontal_edge, final_x);
        window_end.set_margin(vertical_edge, final_y);

        widget_end.remove_css_class("dragging");
    });

    widget.add_controller(gesture);
}
