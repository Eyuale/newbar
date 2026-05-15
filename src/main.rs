use glib::ControlFlow;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Label};

use gtk4_layer_shell::{Edge, Layer, LayerShell};

mod modules;

fn main() {
    let app = Application::builder()
        .application_id("com.example.swaybar")
        .build();

    println!("{}", modules::clock::now());
    app.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Swaybar")
            .default_width(1920)
            .default_height(30)
            .build();

        // Initialize layer shell
        window.init_layer_shell();

        // Set as top layer
        window.set_layer(Layer::Top);

        // Anchor to top/left/right
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, true);

        // Optional: reserve space
        window.auto_exclusive_zone_enable();

        let label = Label::new(Some(&modules::clock::now()));
        let label_clone = label.clone();

        glib::timeout_add_seconds_local(1, move || {
            label_clone.set_label(&modules::clock::now());

            ControlFlow::Continue
        });

        window.set_child(Some(&label));
        window.present();
    });

    app.run();
}
