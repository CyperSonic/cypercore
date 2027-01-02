use std::cell::RefCell;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDateTime, Timelike};
use gtk4::glib::{self, ControlFlow};
use gtk4::prelude::*;
use gtk4::{cairo, Align, Box as GtkBox, DrawingArea, Label, Orientation};

use super::{ClockInstance, ClockTemplate};
use crate::config::{Appearance, DigitalOptions, TextSize, Theme};

type Rgb = (f64, f64, f64);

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
        ClockTemplate::Analog => container.append(&analog_face(appearance)),
        ClockTemplate::Flip => container.append(&flip_face(options, appearance)),
    }

    container
}

/// (card or dial colour, digit and hand colour) for Cairo drawings.
fn palette(theme: Theme) -> (Rgb, Rgb) {
    match theme {
        Theme::Clear | Theme::Light => ((1.0, 1.0, 1.0), (0.196, 0.2, 0.208)),
        Theme::Dark => ((0.16, 0.16, 0.19), (0.95, 0.95, 0.96)),
    }
}

/// Run `update` on `widget` every second, until the widget is removed.
fn every_second<W: IsA<gtk4::Widget>>(widget: &W, update: impl Fn(&W) + 'static) {
    // A weak reference does not keep a removed clock alive.
    let weak = widget.downgrade();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        let Some(widget) = weak.upgrade() else {
            return ControlFlow::Break;
        };
        update(&widget);
        ControlFlow::Continue
    });
}

// ---------- Digital: a framed "10:24 AM" ----------

/// The time, and "AM"/"PM" when using 12-hour time.
fn time_parts(now: NaiveDateTime, hour12: bool) -> (String, String) {
    if hour12 {
        (now.format("%I:%M").to_string(), now.format("%p").to_string())
    } else {
        (now.format("%H:%M").to_string(), String::new())
    }
}

fn digital_face(options: DigitalOptions) -> GtkBox {
    let face = GtkBox::new(Orientation::Vertical, 6);

    let frame = GtkBox::new(Orientation::Horizontal, 8);
    frame.add_css_class("digital-frame");
    frame.set_halign(Align::Center);

    let time = Label::new(None);
    time.add_css_class("digital-time");
    let period = Label::new(None);
    period.add_css_class("digital-period");
    // Sit the small "AM" on the bottom line of the big digits.
    period.set_valign(Align::End);
    period.set_visible(options.hour12);

    frame.append(&time);
    frame.append(&period);
    face.append(&frame);

    let date = Label::new(None);
    date.add_css_class("digital-date");
    date.set_visible(options.show_date);
    face.append(&date);

    let update = move |time: &Label, period: &Label, date: &Label| {
        let now = Local::now().naive_local();
        let (digits, half) = time_parts(now, options.hour12);
        time.set_text(&digits);
        period.set_text(&half);
        date.set_text(&now.format("%a, %d %b %Y").to_string());
    };
    update(&time, &period, &date);
    every_second(&face, move |_| update(&time, &period, &date));

    face
}

// ---------- Analog: white dial with 12, 3, 6, 9 ----------

fn drawing(width: i32, height: i32) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(width);
    area.set_content_height(height);
    area.set_halign(Align::Center);
    area.set_valign(Align::Center);
    every_second(&area, |area| area.queue_draw());
    area
}

fn analog_face(appearance: Appearance) -> DrawingArea {
    let diameter = match appearance.size {
        TextSize::Small => 130,
        TextSize::Medium => 180,
        TextSize::Large => 270,
    };
    let (paper, ink) = palette(appearance.theme);

    let area = drawing(diameter, diameter);
    area.set_draw_func(move |_, context, width, _| {
        if let Err(error) = draw_analog(context, f64::from(width), paper, ink) {
            eprintln!("Could not draw the clock: {error}");
        }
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
    size: f64,
    paper: Rgb,
    ink: Rgb,
) -> Result<(), cairo::Error> {
    let center = size / 2.0;
    let radius = center - 2.0;
    // The point `distance` (a fraction of the radius) along `turn`.
    let point = |turn: f64, distance: f64| {
        let angle = hand_angle(turn);
        (
            center + angle.cos() * radius * distance,
            center + angle.sin() * radius * distance,
        )
    };

    // Face with a double rim.
    context.arc(center, center, radius, 0.0, TAU);
    context.set_source_rgb(paper.0, paper.1, paper.2);
    context.fill_preserve()?;
    context.set_source_rgb(ink.0, ink.1, ink.2);
    context.set_line_width(radius * 0.025);
    context.stroke()?;
    context.arc(center, center, radius * 0.91, 0.0, TAU);
    context.set_line_width(radius * 0.01);
    context.stroke()?;

    // Numbers at the quarters, small marks at the other hours.
    context.select_font_face("sans-serif", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
    context.set_font_size(radius * 0.17);
    for hour in 1..=12 {
        let turn = f64::from(hour) / 12.0;
        if hour % 3 == 0 {
            let text = hour.to_string();
            let extents = context.text_extents(&text)?;
            let (x, y) = point(turn, 0.73);
            context.move_to(
                x - extents.width() / 2.0 - extents.x_bearing(),
                y - extents.height() / 2.0 - extents.y_bearing(),
            );
            context.show_text(&text)?;
        } else {
            let (x, y) = point(turn, 0.76);
            context.new_sub_path();
            context.arc(x, y, radius * 0.014, 0.0, TAU);
            context.fill()?;
        }
    }

    let now = Local::now();
    let second = f64::from(now.second());
    let minute = f64::from(now.minute()) + second / 60.0;
    let hour = f64::from(now.hour() % 12) + minute / 60.0;

    context.set_line_cap(cairo::LineCap::Round);
    // (how far round, tail, length, thickness)
    for (turn, tail, length, thickness) in [
        (hour / 12.0, 0.0, 0.43, 0.045),
        (minute / 60.0, 0.0, 0.64, 0.032),
        (second / 60.0, -0.15, 0.70, 0.012),
    ] {
        let (from_x, from_y) = point(turn, tail);
        let (to_x, to_y) = point(turn, length);
        context.move_to(from_x, from_y);
        context.line_to(to_x, to_y);
        context.set_line_width(radius * thickness);
        context.stroke()?;
    }

    context.arc(center, center, radius * 0.04, 0.0, TAU);
    context.fill()
}

// ---------- Flip: three split cards, hours, minutes, seconds ----------

fn flip_numbers(now: NaiveDateTime, hour12: bool) -> [String; 3] {
    let hour = if hour12 { "%I" } else { "%H" };
    [hour, "%M", "%S"].map(|format| now.format(format).to_string())
}

/// How long one card takes to fall, in seconds.
const FLIP_SECONDS: f64 = 0.6;

/// What the three cards show, and when they last changed.
struct FlipState {
    old: [String; 3],
    new: [String; 3],
    changed: Instant,
}

impl FlipState {
    /// 0.0 when a flip starts, 1.0 when it has finished.
    fn progress(&self) -> f64 {
        (self.changed.elapsed().as_secs_f64() / FLIP_SECONDS).min(1.0)
    }
}

fn flip_face(options: DigitalOptions, appearance: Appearance) -> DrawingArea {
    let card: i32 = match appearance.size {
        TextSize::Small => 80,
        TextSize::Medium => 120,
        TextSize::Large => 190,
    };
    // Space between cards, in the same proportion as the reference.
    let spacing = card * 2 / 13;
    let (paper, ink) = palette(appearance.theme);

    let area = DrawingArea::new();
    area.set_content_width(card * 3 + spacing * 2);
    area.set_content_height(card);
    area.set_halign(Align::Center);
    area.set_valign(Align::Center);

    let now = flip_numbers(Local::now().naive_local(), options.hour12);
    // `Rc<RefCell<..>>` lets the timer write what the draw function reads.
    let state = Rc::new(RefCell::new(FlipState {
        old: now.clone(),
        new: now,
        changed: Instant::now(),
    }));

    let drawn = state.clone();
    area.set_draw_func(move |_, context, _, _| {
        let state = drawn.borrow();
        let progress = state.progress();

        for (index, (old, new)) in (0..).zip(state.old.iter().zip(&state.new)) {
            let x = f64::from(index * (card + spacing));
            // A card whose number did not change stays still.
            let progress = if old == new { 1.0 } else { progress };
            let result = draw_card(
                context,
                x,
                f64::from(card),
                (old, new),
                progress,
                (paper, ink),
            );
            if let Err(error) = result {
                eprintln!("Could not draw the clock: {error}");
            }
        }
    });

    // Look for a new time often, so a flip starts close to the real second.
    let weak = area.downgrade();
    glib::timeout_add_local(Duration::from_millis(100), move || {
        let Some(area) = weak.upgrade() else {
            return ControlFlow::Break;
        };
        let now = flip_numbers(Local::now().naive_local(), options.hour12);
        if now != state.borrow().new {
            {
                let mut state = state.borrow_mut();
                state.old = std::mem::replace(&mut state.new, now);
                state.changed = Instant::now();
            }
            animate(&area, state.clone());
        }
        ControlFlow::Continue
    });

    area
}

/// Repaint on every screen frame until the flip is over, then stop.
fn animate(area: &DrawingArea, state: Rc<RefCell<FlipState>>) {
    // Respect the user's "reduce animation" setting.
    if !area.settings().is_gtk_enable_animations() {
        state.borrow_mut().old = state.borrow().new.clone();
        area.queue_draw();
        return;
    }

    area.add_tick_callback(move |area, _| {
        area.queue_draw();
        if state.borrow().progress() < 1.0 {
            ControlFlow::Continue
        } else {
            ControlFlow::Break
        }
    });
}

/// The moving flap: is it still the top half, and how tall is it (0 to 1)?
fn flap(progress: f64) -> (bool, f64) {
    // Squaring makes it speed up, like something falling.
    let angle = progress * progress * PI;
    (angle < FRAC_PI_2, angle.cos().abs())
}

/// One card part-way through changing from `old` to `new`.
fn draw_card(
    context: &cairo::Context,
    x: f64,
    size: f64,
    (old, new): (&str, &str),
    progress: f64,
    colors: (Rgb, Rgb),
) -> Result<(), cairo::Error> {
    let (falling_from_top, height) = flap(progress);

    // Underneath: the new top is already there, the old bottom still is.
    draw_half(context, x, size, new, true, 1.0, 0.0, colors)?;
    draw_half(context, x, size, old, false, 1.0, 0.0, colors)?;

    // On top: the flap. It darkens as it turns away from the light.
    let shade = 0.35 * (1.0 - height);
    let number = if falling_from_top { old } else { new };
    draw_half(context, x, size, number, falling_from_top, height, shade, colors)
}

/// The top or bottom half of a card, squashed towards the middle line.
#[allow(clippy::too_many_arguments)]
fn draw_half(
    context: &cairo::Context,
    x: f64,
    size: f64,
    number: &str,
    top: bool,
    height: f64,
    shade: f64,
    (paper, ink): (Rgb, Rgb),
) -> Result<(), cairo::Error> {
    // A flap seen edge-on is invisible (and Cairo cannot scale by zero).
    if height < 0.01 {
        return Ok(());
    }

    let gap = (size * 0.02).max(2.0);
    let half = (size - gap) / 2.0;
    let radius = size * 0.115;
    let card_shape = || {
        context.new_path();
        context.arc(x + size - radius, radius, radius, -FRAC_PI_2, 0.0);
        context.arc(x + size - radius, size - radius, radius, 0.0, FRAC_PI_2);
        context.arc(x + radius, size - radius, radius, FRAC_PI_2, PI);
        context.arc(x + radius, radius, radius, PI, PI + FRAC_PI_2);
        context.close_path();
    };

    context.save()?;

    // Scale around the middle line, which acts as the hinge.
    context.translate(0.0, size / 2.0);
    context.scale(1.0, height);
    context.translate(0.0, -size / 2.0);

    let start = if top { 0.0 } else { half + gap };
    context.rectangle(x, start, size, half);
    context.clip();

    card_shape();
    context.set_source_rgb(paper.0, paper.1, paper.2);
    context.fill()?;

    // Tall, narrow digits: measure "00", then stretch it to fit.
    context.select_font_face("sans-serif", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    context.set_font_size(100.0);
    let reference = context.text_extents("00")?;
    let digits = context.text_extents(number)?;

    context.save()?;
    context.translate(x + size / 2.0, size / 2.0);
    context.scale(size * 0.70 / reference.width(), size * 0.61 / reference.height());
    context.move_to(
        -digits.width() / 2.0 - digits.x_bearing(),
        reference.height() / 2.0,
    );
    context.set_source_rgb(ink.0, ink.1, ink.2);
    context.show_text(number)?;
    context.restore()?;

    card_shape();
    context.set_source_rgba(0.0, 0.0, 0.0, shade);
    context.fill()?;

    context.restore()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evening() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2027, 1, 1)
            .and_then(|date| date.and_hms_opt(18, 9, 24))
            .unwrap()
    }

    #[test]
    fn zero_points_up_and_quarter_points_right() {
        assert!((hand_angle(0.0) + FRAC_PI_2).abs() < 1e-9);
        assert!(hand_angle(0.25).abs() < 1e-9);
    }

    #[test]
    fn digital_shows_am_or_pm_only_in_12_hour_time() {
        assert_eq!(time_parts(evening(), true), ("06:09".into(), "PM".into()));
        assert_eq!(time_parts(evening(), false), ("18:09".into(), String::new()));
    }

    #[test]
    fn flap_falls_from_the_top_and_lands_at_the_bottom() {
        assert_eq!(flap(0.0), (true, 1.0));
        let (top, height) = flap(1.0);
        assert!(!top && (height - 1.0).abs() < 1e-9);
    }

    #[test]
    fn flip_has_hours_minutes_and_seconds() {
        assert_eq!(flip_numbers(evening(), false), ["18", "09", "24"]);
    }
}