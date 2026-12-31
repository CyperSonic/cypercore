mod templt;

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow};

use templt::clock::view::create_clock_view;

fn main() {
    let app = Application::builder()
        .application_id("com.desktopwidgets.app")
        .build();

    app.connect_activate(|app| {
        let clock_view = create_clock_view();

        let window = ApplicationWindow::builder()
            .application(app)
            .title("Desktop Widgets")
            .default_width(600)
            .default_height(400)
            .child(&clock_view)
            .build();

        window.present();
    });

    app.run();
}