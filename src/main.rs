mod templt;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Label};

fn main() {
    let app = Application::builder()
        .application_id("com.desktopwidgets.app")
        .build();

    app.connect_activate(|app| {
        let label = Label::new(Some("Desktop Widgets"));

        let window = ApplicationWindow::builder()
            .application(app)
            .title("Desktop Widgets")
            .default_width(600)
            .default_height(400)
            .child(&label)
            .build();

        window.present();
    });

    app.run();
}