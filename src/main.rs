mod config;
mod desktop;
mod interaction;
mod manager;
mod settings_window;
mod storage;
mod templt;

use manager::WidgetManager;

use gtk4::gdk::Display;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, CssProvider, Fixed};

fn main() {
    let app = Application::builder()
        .application_id("io.github.harshcodespaces.Widgets")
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

        // Starting the app twice activates the first copy again.
        if !app.windows().is_empty() {
            return;
        }

        // The Fixed fills the screen-sized window and holds the widgets.
        let fixed = Fixed::new();

        let window = ApplicationWindow::builder()
            .application(app)
            .title("Desktop Widgets")
            .decorated(false)
            .child(&fixed)
            .build();

        window.add_css_class("desktop-widget");
        desktop::setup_surface(&window);
        window.present();

        WidgetManager::start(&window, &fixed, storage::load());
    });

    app.run();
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