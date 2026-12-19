use adw::gtk;
use adw::prelude::*;

fn main() {
    let app = adw::Application::builder()
        .application_id("com.esteladac.ProxmoxClient")
        .build();

    app.connect_activate(move |app| {
        let sidebar_header = adw::HeaderBar::new();

        let sidebar_view = adw::ToolbarView::new();
        sidebar_view.add_top_bar(&sidebar_header);

        let sidebar_page = adw::NavigationPage::builder()
            .title("Sidebar")
            .child(&sidebar_view)
            .build();

        let content_header = adw::HeaderBar::new();

        let content_view = adw::ToolbarView::new();
        content_view.add_top_bar(&content_header);

        let content_page = adw::NavigationPage::builder()
            .title("Proxmox Client")
            .child(&content_view)
            .build();

        let navigation_split_view = adw::NavigationSplitView::builder()
            .sidebar(&sidebar_page)
            .content(&content_page)
            .build();

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Proxmox Client")
            .default_width(1000)
            .default_height(600)
            .content(&navigation_split_view)
            .build();
        window.add_css_class("devel");
        window.present();
    });

    app.run();
}
