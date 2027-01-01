use gtk4::prelude::*;
use gtk4::{gdk, glib, Box as GtkBox, Button, GestureClick, Orientation, Popover};

/// One line of the menu.
pub struct MenuItem {
    pub label: &'static str,
    pub enabled: bool,
    pub action: Box<dyn Fn()>,
}

/// Open a menu when `widget` is right-clicked.
/// `items` is called on every click, so labels are always up to date.
pub fn enable_context_menu(widget: &GtkBox, items: impl Fn() -> Vec<MenuItem> + 'static) {
    let click = GestureClick::new();
    click.set_button(gdk::BUTTON_SECONDARY);

    click.connect_pressed(move |gesture, _, x, y| {
        let Some(widget) = gesture.widget() else {
            return;
        };
        gesture.set_state(gtk4::EventSequenceState::Claimed);

        let popover = Popover::new();
        popover.set_parent(&widget);
        // Point the menu at the spot that was clicked.
        popover.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));

        let list = GtkBox::new(Orientation::Vertical, 4);

        for item in items() {
            let button = Button::with_label(item.label);
            button.set_sensitive(item.enabled);

            let popover_weak = popover.downgrade();
            let action = std::rc::Rc::new(item.action);

            button.connect_clicked(move |_| {
                if let Some(popover) = popover_weak.upgrade() {
                    popover.popdown();
                }
                // Run after this click is finished, because the action
                // may destroy the widget that owns the menu.
                let action = action.clone();
                glib::idle_add_local_once(move || action());
            });

            list.append(&button);
        }

        popover.set_child(Some(&list));

        // A popover added with `set_parent` must be removed by us.
        popover.connect_closed(|popover| {
            let popover = popover.clone();
            glib::idle_add_local_once(move || popover.unparent());
        });

        popover.popup();
    });

    widget.add_controller(click);
}