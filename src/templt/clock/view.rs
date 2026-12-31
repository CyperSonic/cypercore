use chrono::Local;
use gtk4::glib::{self, ControlFlow};
use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, Orientation};
use std::time::Duration;

pub fn create_clock_view() -> GtkBox {
    let clock_label = Label::new(None);
    clock_label.set_halign(gtk4::Align::Center);
    clock_label.set_valign(gtk4::Align::Center);

    clock_label.set_hexpand(true);
    clock_label.set_vexpand(true);

    clock_label.set_text(
        &Local::now().format("%H:%M:%S").to_string()
    );

    let container = GtkBox::new(Orientation::Vertical, 0);
    container.set_hexpand(true);
    container.set_vexpand(true);

    container.append(&clock_label);

    let label = clock_label.clone();

    glib::timeout_add_local(Duration::from_secs(1), move || {
        let current_time = Local::now()
            .format("%H:%M:%S")
            .to_string();

        label.set_text(&current_time);

        ControlFlow::Continue
    });

    container
}