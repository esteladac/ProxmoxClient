use adw::gtk;
use adw::prelude::*;
use gtk::{gio, glib};

async fn check_connexion(
    ip: &str,
    username: &str,
    password: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let url = format!("https://{ip}");
    let usr = format!("{username}@pam");

    let client = proxmox_client::ProxmoxClient::builder(&url)
        .accept_invalid_certs(true)
        .build()?;

    client.login(&usr, password).await?;

    let version = client.version().await?;
    match version.version {
        Some(version) => Ok(version),
        _ => Err(std::io::Error::other("Version not found").into()),
    }
}

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let runtime_handle = runtime.handle().clone();

    let app = adw::Application::builder()
        .application_id("com.esteladac.ProxmoxClient")
        .build();

    app.connect_activate(move |app| {
        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Proxmox Client")
            .default_width(1000)
            .default_height(600)
            .build();

        let open_preferences = gio::SimpleAction::new("open_preferences", None);
        let window_clone = window.clone();

        open_preferences.connect_activate(gtk::glib::clone!(
            #[strong] runtime_handle,
            move |_, _| {
                let preferences_dialog = adw::PreferencesDialog::new();

                let ip_field = adw::EntryRow::builder()
                    .title("Server IP")
                    .build();
                let ip_group = adw::PreferencesGroup::builder()
                    .title("Server informations")
                    .build();
                ip_group.add(&ip_field);

                let credentials_username_field = adw::EntryRow::builder()
                    .title("Username")
                    .build();
                let credentials_password_field = adw::PasswordEntryRow::builder()
                    .title("Password")
                    .build();

                let credentials_group = adw::PreferencesGroup::builder()
                    .title("Credentials")
                    .build();
                credentials_group.add(&credentials_username_field);
                credentials_group.add(&credentials_password_field);

                let test_connexion_button = adw::ButtonRow::builder()
                    .title("Test connexion")
                    .build();
                let test_connexion_group = adw::PreferencesGroup::new();
                let test_connexion_created = std::cell::Cell::new(false);

                let connection_row = adw::ActionRow::builder()
                    .title("Connexion test")
                    .subtitle("Trying to contact your server")
                    .build();
                let connexion_indicator = gtk::Stack::new();

                connexion_indicator.add_named(&adw::Spinner::new(), Some("running"));
                connexion_indicator.add_named(
                    &gtk::Image::from_icon_name("dialog-warning-symbolic"),
                    Some("failed"),
                );
                connexion_indicator.add_named(
                    &gtk::Image::from_icon_name("builder-check-symbolic"),
                    Some("success"),
                );

                test_connexion_button.connect_activated(gtk::glib::clone!(
                    #[weak] preferences_dialog,
                    #[strong] runtime_handle,
                    #[strong] test_connexion_group,
                    #[strong] connection_row,
                    #[strong] connexion_indicator,
                    #[weak] ip_field,
                    #[weak] credentials_username_field,
                    #[weak] credentials_password_field,
                    move |_| {

                        if !test_connexion_created.get() {
                            connection_row.add_suffix(&connexion_indicator);
                            test_connexion_group.add(&connection_row);
                            preferences_dialog.set_content_height(-1);
                            test_connexion_created.set(true);
                        }

                        let ip = ip_field.text();
                        let username = credentials_username_field.text();
                        let password = credentials_password_field.text();

                        connexion_indicator.set_visible_child_name("running");
                        let task = runtime_handle.spawn(async move {
                            check_connexion(&ip, &username, &password).await
                        });

                        let connexion_indicator_clone = connexion_indicator.clone();
                        let connection_row_clone = connection_row.clone();

                        gtk::glib::MainContext::default().spawn_local(async move {
                            let result = task.await.unwrap();
                            match result {
                                Ok(msg) => {
                                    connexion_indicator_clone.set_visible_child_name("success");
                                    connection_row_clone.set_subtitle(&msg);
                                }
                                Err(error) => {
                                    connection_row_clone.set_subtitle(&error.to_string());
                                    connexion_indicator_clone.set_visible_child_name("failed");
                                }
                            }
                        });
                    }
                ));

                test_connexion_group.add(&test_connexion_button);

                let preferences_page = adw::PreferencesPage::new();
                preferences_page.add(&ip_group);
                preferences_page.add(&credentials_group);
                preferences_page.add(&test_connexion_group);

                preferences_dialog.add(&preferences_page);
                preferences_dialog.present(Some(&window_clone));
            }
        ));

        window.add_action(&open_preferences);

        let show_about = gio::SimpleAction::new("show_about", None);
        let window_clone = window.clone();

        show_about.connect_activate(move |_, _| {
            let about_dialog = adw::AboutDialog::builder()
                .application_name("Proxmox Client")
                .application_icon("com.esteladac.ProxmoxClient")
                .version("0.0.1")
                .developer_name("Esteladac")
                .comments(
                    "A native GNOME app to manage your Proxmox VE server from your desktop, written in rust",
                )
                .issue_url("https://github.com/esteladac/ProxmoxClient/issues")
                .developers(vec!["Esteladac"])
                .build();

            about_dialog.present(Some(&window_clone));
        });
        window.add_action(&show_about);

        let menu = gio::Menu::new();
        menu.append(Some("_Preferences"), Some("win.open_preferences"));
        menu.append(Some("_About Proxmox Client"), Some("win.show_about"));

        let menu_button = gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .menu_model(&menu)
            .build();

        let sidebar_header = adw::HeaderBar::new();
        sidebar_header.pack_end(&menu_button);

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

        window.set_content(Some(&navigation_split_view));
        window.add_css_class("devel");
        window.present();
    });

    app.run();
}
