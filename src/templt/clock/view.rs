use std::f64::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use chrono::{Local, NaiveDateTime, Timelike};
use gtk4::glib::{self, ControlFlow};
use gtk4::prelude::*;
use gtk4::{cairo, Box as GtkBox, DrawingArea, Label, Orientation};

use super::{ClockInstance, ClockTemplate};
use crate::config::{Appearance, DigitalOptions, TextSize, Theme};

pub fn create_clock_view(
    clock: &ClockInstance,
    options: DigitalOptions,
    appearance: Appearance,
) -> GtkBox {
    let container = GtkBox::new(Orientation::Vertical, 0);
    container.add_css_class("clock-container");

    // Rust picks a class name; style.css decides what it looks like.
    container.add_css_class(match appearance.theme {
        Theme::Clear => "theme-clear",
        Theme::Dark => "theme-dark",
        Theme::Light => "theme-light",
    });
    container.add_css_class(match appearance.size {
        TextSize::Small => "size-small",
        TextSize::Medium => "size-medium",
        TextSize::Large => "size-large",
    });

    match clock.template {
        ClockTemplate::Digital => container.append(&digital_face(options)),
        ClockTemplate::Analog => {
            container.add_css_class("analog");
            container.append(&analog_face(appearance));
        }
        ClockTemplate::Flip => container.append(&text_face("Flip template coming soon")),
        ClockTemplate::Minimal => container.append(&text_face("Minimal template coming soon")),
    }

    container
}

fn text_face(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.add_css_class("clock-label");
    label.set_hexpand(true);
    label.set_vexpand(true);
    label
}

/// The `chrono` format string for the time.
fn time_format(hour12: bool) -> &'static str {
    // %H: 00-23. %I: 01-12. %p: AM or PM.
    if hour12 { "%I:%M:%S %p" } else { "%H:%M:%S" }
}

fn digital_text(now: NaiveDateTime, options: DigitalOptions) -> String {
    let time = now.format(time_format(options.hour12)).to_string();

    if options.show_date {
        // For example: 13:05:09, then "Fri, 01 Jan 2027" below it.
        format!("{time}\n{}", now.format("%a, %d %b %Y"))
    } else {
        time
    }
}

fn digital_face(options: DigitalOptions) -> Label {
    let now = move || digital_text(Local::now().naive_local(), options);
    let label = text_face(&now());
    label.set_justify(gtk4::Justification::Center);

    // A weak reference does not keep a removed clock alive.
    let weak = label.downgrade();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        // The clock was removed: stop this timer.
        let Some(label) = weak.upgrade() else {
            return ControlFlow::Break;
        };
        label.set_text(&now());
        ControlFlow::Continue
    });

    label
}

fn analog_face(appearance: Appearance) -> DrawingArea {
    let diameter = match appearance.size {
        TextSize::Small => 120,
        TextSize::Medium => 160,
        TextSize::Large => 240,
    };
    // CSS cannot colour Cairo drawings for us, so choose the ink here.
    let ink = match appearance.theme {
        Theme::Light => (0.12, 0.12, 0.18),
        Theme::Clear | Theme::Dark => (1.0, 1.0, 1.0),
    };

    let area = DrawingArea::new();
    area.set_content_width(diameter);
    area.set_content_height(diameter);
    area.set_hexpand(true);
    area.set_vexpand(true);

    // GTK calls this whenever the area must be painted.
    area.set_draw_func(move |_, context, width, height| {
        if let Err(error) = draw_analog(context, f64::from(width), f64::from(height), ink) {
            eprintln!("Could not draw the clock: {error}");
        }
    });

    // Ask for a repaint every second.
    let weak = area.downgrade();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        let Some(area) = weak.upgrade() else {
            return ControlFlow::Break;
        };
        area.queue_draw();
        ControlFlow::Continue
    });

    area
}

/// Angle in radians for a hand that has gone `turn` of the way round (0 to 1).
/// Cairo's zero angle points at 3 o'clock, so we rotate back a quarter turn.
fn hand_angle(turn: f64) -> f64 {
    turn * TAU - FRAC_PI_2
}

fn draw_analog(
    context: &cairo::Context,
    width: f64,
    height: f64,
    (red, green, blue): (f64, f64, f64),
) -> Result<(), cairo::Error> {
    let (center_x, center_y) = (width / 2.0, height / 2.0);
    let radius = width.min(height) / 2.0 - 4.0;

    // Dial: a dark disc with a white rim.
    context.arc(center_x, center_y, radius, 0.0, TAU);
    // A faint tint of the ink colour fills the dial.
    context.set_source_rgba(red, green, blue, 0.08);
    context.fill_preserve()?;
    context.set_source_rgb(red, green, blue);
    context.set_line_width(2.0);
    context.stroke()?;

    // A line from the centre area, `from` and `to` as fractions of the radius.
    let line = |turn: f64, from: f64, to: f64, thickness: f64| {
        let angle = hand_angle(turn);
        let (cos, sin) = (angle.cos(), angle.sin());
        context.move_to(center_x + cos * radius * from, center_y + sin * radius * from);
        context.line_to(center_x + cos * radius * to, center_y + sin * radius * to);
        context.set_line_width(thickness);
        context.stroke()
    };

    context.set_line_cap(cairo::LineCap::Round);

    for hour in 0..12 {
        line(f64::from(hour) / 12.0, 0.85, 0.95, 2.0)?;
    }

    let now = Local::now();
    let second = f64::from(now.second());
    let minute = f64::from(now.minute()) + second / 60.0;
    let hour = f64::from(now.hour() % 12) + minute / 60.0;

    line(hour / 12.0, 0.0, 0.5, 5.0)?;
    line(minute / 60.0, 0.0, 0.75, 3.0)?;
    context.set_source_rgb(0.3, 0.65, 1.0);
    line(second / 60.0, 0.0, 0.8, 1.5)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_points_up_and_quarter_points_right() {
        assert!((hand_angle(0.0) + FRAC_PI_2).abs() < 1e-9);
        assert!(hand_angle(0.25).abs() < 1e-9);
    }

    #[test]
    fn digital_text_follows_the_options() {
        let now = chrono::NaiveDate::from_ymd_opt(2027, 1, 1)
            .and_then(|date| date.and_hms_opt(13, 5, 9))
            .unwrap();

        let plain = DigitalOptions::default();
        assert_eq!(digital_text(now, plain), "13:05:09");

        let both = DigitalOptions { hour12: true, show_date: true };
        assert_eq!(digital_text(now, both), "01:05:09 PM\nFri, 01 Jan 2027");
    }
}