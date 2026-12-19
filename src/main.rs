use adw::gtk;
use adw::prelude::*;

fn main() {
    let app = adw::Application::builder()
        .application_id("com.esteladac.ProxmoxClient")
        .build();

    app.connect_activate(|app| {
        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Proxmox Client")
            .default_width(350)
            .build();
        window.present();
    });

    app.run();
}
