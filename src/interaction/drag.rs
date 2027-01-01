use std::cell::Cell;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, EventSequenceState, Fixed, GestureDrag, PickFlags};

/// Make `widget` draggable inside `fixed`.
/// `on_grab()` runs when a drag starts; return `false` to refuse it.
/// `on_drop(x, y)` runs once after each drag with the final position.
/// The returned gesture lets the caller remove dragging later.
pub fn enable_dragging(
    fixed: &Fixed,
    widget: &GtkBox,
    on_grab: impl Fn() -> bool + 'static,
    on_drop: impl Fn(f64, f64) + 'static,
) -> GestureDrag {
    // Where the widget was when the drag began.
    // `None` means we are not dragging it.
    let origin: Rc<Cell<Option<(f64, f64)>>> = Rc::new(Cell::new(None));

    // Where we last moved it. GTK applies a move at the next layout,
    // so we remember the value instead of asking GTK straight away.
    let latest = Rc::new(Cell::new((0.0, 0.0)));

    // By default this gesture listens to the primary (left) button.
    let gesture = GestureDrag::new();

    let widget_begin = widget.clone();
    let origin_begin = origin.clone();
    let latest_begin = latest.clone();

    gesture.connect_drag_begin(move |gesture, press_x, press_y| {
        let Some(fixed) = gesture.widget().and_downcast::<Fixed>() else {
            return;
        };

        // Which widget is under the pointer?
        let hit = fixed.pick(press_x, press_y, PickFlags::DEFAULT);

        // Accept the clock itself or anything inside it (the label).
        let on_widget = hit.is_some_and(|hit| {
            &hit == widget_begin.upcast_ref::<gtk4::Widget>()
                || hit.is_ancestor(&widget_begin)
        });

        if !on_widget {
            gesture.set_state(EventSequenceState::Denied);
            return;
        }

        // The outer top-left corner, including padding and border.
        // (`child_position` would give the inner content corner.)
        let Some(bounds) = widget_begin.compute_bounds(&fixed) else {
            return;
        };
        let start = (f64::from(bounds.x()), f64::from(bounds.y()));

        // A locked widget refuses the drag.
        if !on_grab() {
            gesture.set_state(EventSequenceState::Denied);
            return;
        }

        gesture.set_state(EventSequenceState::Claimed);

        origin_begin.set(Some(start));
        latest_begin.set(start);
        widget_begin.add_css_class("dragging");
    });

    let widget_update = widget.clone();
    let origin_update = origin.clone();
    let latest_update = latest.clone();

    gesture.connect_drag_update(move |gesture, offset_x, offset_y| {
        let Some((x, y)) = origin_update.get() else {
            return;
        };
        let Some(fixed) = gesture.widget().and_downcast::<Fixed>() else {
            return;
        };

        // The furthest the widget can go while staying fully on screen.
        let Some(bounds) = widget_update.compute_bounds(&fixed) else {
            return;
        };
        let max_x = (f64::from(fixed.width()) - f64::from(bounds.width())).max(0.0);
        let max_y = (f64::from(fixed.height()) - f64::from(bounds.height())).max(0.0);

        let new_x = (x + offset_x).clamp(0.0, max_x);
        let new_y = (y + offset_y).clamp(0.0, max_y);

        fixed.move_(&widget_update, new_x, new_y);
        latest_update.set((new_x, new_y));
    });

    let widget_end = widget.clone();

    gesture.connect_drag_end(move |_, _, _| {
        // `take` resets to `None` and tells us whether a drag was active.
        if origin.take().is_some() {
            widget_end.remove_css_class("dragging");
            let (x, y) = latest.get();
            on_drop(x, y);
        }
    });

    // Attach to the stationary parent, not the moving child.
    fixed.add_controller(gesture.clone());
    gesture
}