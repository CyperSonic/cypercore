
mod config;
mod interaction;
mod templt;

use config::{WidgetConfig, WidgetPosition};
use interaction::drag::enable_dragging;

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
    let app = Application::builder()
        .application_id("com.desktopwidgets.app")
        .build();

    app.connect_startup(|_| {
        load_css();
    });

    app.connect_activate(|app| {
        let clock = ClockInstance::new(
            1,
            ClockTemplate::Digital,
        );

        let clock_view = create_clock_view(&clock);

        let window = ApplicationWindow::builder()
            .application(app)
            .title("Desktop Widgets")
            .default_width(320)
            .default_height(160)
            .decorated(false)
            .resizable(false)
            .child(&clock_view)
            .build();

        window.add_css_class("desktop-widget");

        window.init_layer_shell();
        window.set_layer(Layer::Bottom);

        let config = WidgetConfig::new();

        configure_position(&window, &config);

        enable_dragging(
            &window,
            &clock_view,
            config.position,
            config.margin_x,
            config.margin_y,
        );

        window.set_keyboard_mode(KeyboardMode::None);
        window.set_exclusive_zone(0);

        window.present();
    });

    app.run();
}

fn configure_position(
    window: &ApplicationWindow,
    config: &WidgetConfig,
) {
    match config.position {
        WidgetPosition::TopLeft => {
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Left, true);

            window.set_margin(Edge::Top, config.margin_y);
            window.set_margin(Edge::Left, config.margin_x);
        }

        WidgetPosition::TopRight => {
            window.set_anchor(Edge::Top, true);
            window.set_anchor(Edge::Right, true);

            window.set_margin(Edge::Top, config.margin_y);
            window.set_margin(Edge::Right, config.margin_x);
        }

        WidgetPosition::BottomLeft => {
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Left, true);

            window.set_margin(Edge::Bottom, config.margin_y);
            window.set_margin(Edge::Left, config.margin_x);
        }

        WidgetPosition::BottomRight => {
            window.set_anchor(Edge::Bottom, true);
            window.set_anchor(Edge::Right, true);

            window.set_margin(Edge::Bottom, config.margin_y);
            window.set_margin(Edge::Right, config.margin_x);
        }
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
