use chrono::Local;
use gtk4::glib::{self, ControlFlow};
use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, Orientation};
use std::time::Duration;

use super::{ClockInstance, ClockTemplate};

pub fn create_clock_view(clock: &ClockInstance) -> GtkBox {
    let clock_label = Label::new(None);
    clock_label.add_css_class("clock-label");

    clock_label.set_halign(gtk4::Align::Center);
    clock_label.set_valign(gtk4::Align::Center);
    clock_label.set_hexpand(true);
    clock_label.set_vexpand(true);

    let container = GtkBox::new(Orientation::Vertical, 0);
    container.add_css_class("clock-container");

    container.set_hexpand(true);
    container.set_vexpand(true);

    container.append(&clock_label);

    match clock.template {
        ClockTemplate::Digital => {
            clock_label.set_text(
                &Local::now().format("%H:%M:%S").to_string()
            );

            // A weak reference does not keep a removed clock alive.
            let label = clock_label.downgrade();

            glib::timeout_add_local(
                Duration::from_secs(1),
                move || {
                    let current_time = Local::now()
                        .format("%H:%M:%S")
                        .to_string();

                    // The clock was removed: stop this timer.
                    let Some(label) = label.upgrade() else {
                        return ControlFlow::Break;
                    };

                    label.set_text(&current_time);

                    ControlFlow::Continue
                },
            );
        }

        ClockTemplate::Analog => {
            clock_label.set_text("Analog template coming soon");
        }

        ClockTemplate::Flip => {
            clock_label.set_text("Flip template coming soon");
        }

        ClockTemplate::Minimal => {
            clock_label.set_text("Minimal template coming soon");
        }
    }

    container
}