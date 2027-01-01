mod config;
mod desktop;
mod interaction;
mod storage;
mod templt;

use config::WidgetConfig;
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
        let fixed_drop = fixed.clone();
        let clock_drop = clock_view.clone();

        enable_dragging(
            &fixed,
            &clock_view,
            // On grab: take input from the whole screen.
            move || desktop::accept_input_everywhere(&window_grab),
            // On drop: shrink the input region, then remember the position.
            move |x, y| {
                desktop::set_input_region(&window_drop, &clock_drop, x, y);
                save_position(&fixed_drop, &clock_drop, x, y);
            },
        );

        window.present();

        place_when_ready(&window, &fixed, &clock_view, storage::load());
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

        let (free_x, free_y) = free_space(fixed, &bounds);
        let (x, y) = config.coordinates(free_x, free_y);

        fixed.move_(&widget, x, y);
        desktop::set_input_region(&window, &widget, x, y);

        ControlFlow::Break
    });
}

/// The screen size minus the widget size.
fn free_space(fixed: &Fixed, bounds: &gtk4::graphene::Rect) -> (f64, f64) {
    (
        f64::from(fixed.width()) - f64::from(bounds.width()),
        f64::from(fixed.height()) - f64::from(bounds.height()),
    )
}

fn save_position(fixed: &Fixed, widget: &gtk4::Box, x: f64, y: f64) {
    // Only the size is used here, so ask for the widget's own bounds.
    let Some(bounds) = widget.compute_bounds(widget) else {
        return;
    };

    let (free_x, free_y) = free_space(fixed, &bounds);
    let config = WidgetConfig::from_coordinates(x, y, free_x, free_y);

    // A failed save should be reported, not crash the app.
    if let Err(error) = storage::save(&config) {
        eprintln!("Could not save the position: {error}");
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