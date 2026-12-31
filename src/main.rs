
mod templt;

use gtk4::gdk::Display;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CssProvider};

use gtk4_layer_shell::{
    Edge,
    KeyboardMode,
    Layer,
    LayerShell,
};

use templt::clock::view::create_clock_view;
use templt::clock::{ClockInstance, ClockTemplate};

fn main() {
    // Create the GTK application.
    let app = Application::builder()
        .application_id("com.desktopwidgets.app")
        .build();

    // Load CSS when the application starts.
    app.connect_startup(|_| {
        load_css();
    });

    // Create the desktop clock.
    app.connect_activate(|app| {
        let clock = ClockInstance::new(
            1,
            ClockTemplate::Digital,
        );

        let clock_view = create_clock_view(&clock);

        // Create the GTK window.
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Desktop Widgets")
            .default_width(240)
            .default_height(100)
            .decorated(false)
            .resizable(false)
            .child(&clock_view)
            .build();

        // Apply the desktop widget CSS class.
        window.add_css_class("desktop-widget");

        // Initialise Wayland Layer Shell.
        window.init_layer_shell();

        // Place the widget above the desktop background.
        window.set_layer(Layer::Bottom);

        // Anchor the widget to the top-left.
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Left, true);

        // Set margins.
        window.set_margin(Edge::Top, 30);
        window.set_margin(Edge::Left, 30);

        // Configure keyboard and desktop space.
        window.set_keyboard_mode(KeyboardMode::None);
        window.set_exclusive_zone(0);

        // Display the widget.
        window.present();
    });

    // Start GTK's event loop.
    app.run();
}

// Load the GTK4 CSS stylesheet.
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
