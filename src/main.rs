mod config;
mod desktop;
mod interaction;
mod templt;

use config::{WidgetConfig, WidgetPosition};
use interaction::drag::enable_dragging;

use gtk4::gdk::Display;
use gtk4::glib::ControlFlow;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CssProvider, Fixed};

use templt::clock::view::create_clock_view;
use templt::clock::{ClockInstance, ClockTemplate};

fn main() {
    let app = Application::builder()
        .application_id("com.desktopwidgets.app")
        .build();

    app.connect_startup(|_| {
        load_css();
    });

    app.connect_activate(|app| {
        // Fail with a clear message instead of opening a broken window.
        if !gtk4_layer_shell::is_supported() {
            eprintln!("This desktop does not support Layer Shell.");
            return;
        }

        let clock = ClockInstance::new(
            1,
            ClockTemplate::Digital,
        );

        // Create the clock widget.
        let clock_view = create_clock_view(&clock);

        // The Fixed fills the screen-sized window.
        let fixed = Fixed::new();

        // Temporary spot; the real one needs the screen size (see below).
        fixed.put(&clock_view, 0.0, 0.0);

        // No default size: the four anchors decide it.
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Desktop Widgets")
            .decorated(false)
            .child(&fixed)
            .build();

        window.add_css_class("desktop-widget");

        desktop::setup_surface(&window);

        let window_grab = window.clone();
        let window_drop = window.clone();
        let clock_drop = clock_view.clone();

        enable_dragging(
            &fixed,
            &clock_view,
            // On grab: take input from the whole screen.
            move || desktop::accept_input_everywhere(&window_grab),
            // On drop: shrink back to the clock's new rectangle.
            move |x, y| desktop::set_input_region(&window_drop, &clock_drop, x, y),
        );

        window.present();

        place_when_ready(&window, &fixed, &clock_view, WidgetConfig::new());
    });

    app.run();
}

/// Wait for the first layout, then place the widget and set the input region.
fn place_when_ready(
    window: &ApplicationWindow,
    fixed: &Fixed,
    widget: &gtk4::Box,
    config: WidgetConfig,
) {
    let window = window.clone();
    let widget = widget.clone();

    // Runs before each frame until we return `Break`.
    fixed.add_tick_callback(move |fixed, _| {
        let Some(bounds) = widget.compute_bounds(fixed) else {
            return ControlFlow::Continue;
        };

        // Sizes are 0 until the compositor and GTK have laid things out.
        if fixed.width() == 0 || bounds.width() == 0.0 {
            return ControlFlow::Continue;
        }

        let (x, y) = initial_position(
            &config,
            f64::from(fixed.width()) - f64::from(bounds.width()),
            f64::from(fixed.height()) - f64::from(bounds.height()),
        );

        fixed.move_(&widget, x, y);
        desktop::set_input_region(&window, &widget, x, y);

        ControlFlow::Break
    });
}

/// `free_x` and `free_y` are the screen size minus the widget size.
fn initial_position(config: &WidgetConfig, free_x: f64, free_y: f64) -> (f64, f64) {
    let margin_x = f64::from(config.margin_x);
    let margin_y = f64::from(config.margin_y);

    match config.position {
        WidgetPosition::TopLeft => (margin_x, margin_y),
        WidgetPosition::TopRight => (free_x - margin_x, margin_y),
        WidgetPosition::BottomLeft => (margin_x, free_y - margin_y),
        WidgetPosition::BottomRight => (free_x - margin_x, free_y - margin_y),
    }
}

fn load_css() {
    let provider = CssProvider::new();

    provider.load_from_data(
        include_str!("style.css")
    );

    let display = Display::default()
        .expect("Could not connect to display");

    gtk4::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}