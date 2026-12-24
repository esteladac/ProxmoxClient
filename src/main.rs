use adw::gtk;
use adw::prelude::*;
use gtk::{gio, glib};

enum ProxmoxAuthMode {
    Token,
    Credentials,
}

async fn check_connexion(
    ip: &str,
    username: &str,
    password: &str,
    mode: ProxmoxAuthMode,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let protocol: &str;
    let url = match ip.split_once("://") {
        Some(data) => {
            protocol = data.0;
            ip.to_string()
        }
        None => {
            protocol = "https";
            format!("https://{ip}")
        }
    };

    let allow_insecure = match protocol {
        "https" => false,
        "http" => true,
        _ => return Err(std::io::Error::other("Wrong protocol").into()),
    };

    let client = match mode {
        ProxmoxAuthMode::Token => proxmox_client::ProxmoxClient::builder(&url)
            .accept_invalid_certs(true)
            .api_token(username, password)
            .allow_insecure_http(allow_insecure)
            .build()?,
        ProxmoxAuthMode::Credentials => proxmox_client::ProxmoxClient::builder(&url)
            .accept_invalid_certs(true)
            .allow_insecure_http(allow_insecure)
            .build()?,
    };

    if matches!(mode, ProxmoxAuthMode::Credentials) {
        client.login(username, password).await?;
    };

    let version = client.version().await?;
    match version.version {
        Some(version) => Ok(version),
        _ => Err(std::io::Error::other("Version not found").into()),
    }
}

async fn get_password() -> oo7::Result<String> {
    let keyring = oo7::Keyring::new().await?;
    let attributes = &[("type", "password")];
    let items = keyring.search_items(attributes).await?;
    let value = match items.first() {
        Some(item) => item.secret().await?,
        None => return Ok(String::from("")),
    };
    match value.as_str() {
        Some(text) => Ok(String::from(text)),
        _ => Ok(String::from("Error")),
    }
}

async fn set_password(password: String) -> oo7::Result<()> {
    let keyring = oo7::Keyring::new().await?;
    let attributes = &[("type", "password")];
    keyring
        .create_item("ProxmoxClient", attributes, password, true)
        .await?;
    Ok(())
}

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();

    let runtime_handle = runtime.handle().clone();

    runtime_handle.spawn(get_password());

    let app = adw::Application::builder()
        .application_id("com.esteladac.ProxmoxClient")
        .build();

    let settings = gio::Settings::new("com.esteladac.ProxmoxClient");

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
            #[weak] settings,
            move |_, _| {
                let preferences_dialog = adw::PreferencesDialog::new();
                let preferences_page = adw::PreferencesPage::new();

                let ip_field = adw::EntryRow::builder()
                    .title("Server IP")
                    .activates_default(false)
                    .build();
                settings.bind("server-address",&ip_field,"text").build();
                let ip_group = adw::PreferencesGroup::builder()
                    .title("Server informations")
                    .build();
                ip_group.add(&ip_field);

                let credentials_username_field = adw::EntryRow::builder()
                    .title("Username")
                    .build();
                settings.bind("username",&credentials_username_field,"text").build();
                let credentials_password_field = adw::PasswordEntryRow::builder()
                    .title("Password")
                    .text(
                        match runtime_handle.block_on(get_password()) {
                            Ok(password) => password,
                            Err(error) => format!("Error: {}", error)
                        }
                    )
                    .build();

                credentials_password_field.connect_changed(glib::clone!(
                    #[strong] runtime_handle,
                    #[weak] credentials_password_field,
                    move |_| {
                        runtime_handle.spawn(set_password(String::from(credentials_password_field.text())));
                    }
                ));
                let selector_options = gtk::StringList::new(&[
                    "pam",
                    "pve",
                ]);
                let credentials_type_selector = adw::ComboRow::builder()
                    .model(&selector_options)
                    .title("Authentification Mode")
                    .build();
                settings.bind("auth-mode", &credentials_type_selector, "selected").build();
                let token_auth_switch = adw::SwitchRow::builder()
                    .title("Use API token")
                    .build();
                settings.bind("server-mode", &token_auth_switch, "active").build();
                let credentials_advanced_field = adw::ExpanderRow::builder()
                    .title("Advanced settings")
                    .build();
                credentials_advanced_field.add_row(&credentials_type_selector);
                credentials_advanced_field.add_row(&token_auth_switch);
                credentials_advanced_field.connect_expanded_notify(glib::clone!(
                    #[weak] preferences_dialog,
                    move |_| {
                        glib::timeout_add_local_once(
                            std::time::Duration::from_millis(135),
                            glib::clone!(
                                #[weak] preferences_dialog,
                                move || {
                                    preferences_dialog.set_content_height(-1);
                                }
                            ),
                        );
                    }
                ));
                let credentials_advanced_group = adw::PreferencesGroup::new();
                credentials_advanced_group.add(&credentials_advanced_field);

                let credentials_user_group = adw::PreferencesGroup::builder()
                    .title("Credentials")
                    .build();
                credentials_user_group.add(&credentials_username_field);
                credentials_user_group.add(&credentials_password_field);

                let credentials_token_field = adw::EntryRow::builder()
                    .title("API Token")
                    .build();
                // Password there

                let credentials_token_name_field = adw::EntryRow::builder()
                    .title("Token Name")
                    .build();
                settings.bind("token-name", &credentials_token_name_field, "text").build();

                let credentials_token_username_field = adw::EntryRow::builder()
                    .title("Username")
                    .build();
                settings.bind("username", &credentials_token_username_field, "text").build();

                let credentials_token_group = adw::PreferencesGroup::builder()
                    .title("Credentials")
                    .build();
                credentials_token_group.add(&credentials_token_field);
                credentials_token_group.add(&credentials_token_username_field);
                credentials_token_group.add(&credentials_token_name_field);


                settings.connect_changed(Some("server-mode"), glib::clone!(
                    #[weak] preferences_page,
                    #[strong] credentials_token_group,
                    #[strong] credentials_user_group,
                    #[strong] preferences_dialog,
                    #[weak] settings,
                    move |_, key| {
                        if settings.boolean(key) {
                            preferences_page.remove(&credentials_user_group);
                            preferences_page.insert(&credentials_token_group, 1);
                            preferences_dialog.set_content_height(-1);

                        } else {
                            preferences_page.remove(&credentials_token_group);
                            preferences_page.insert(&credentials_user_group, 1);
                            preferences_dialog.set_content_height(-1);
                        }
                    }
                ));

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
                    &gtk::Image::from_icon_name("check-outlined-symbolic"),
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
                    #[weak] credentials_type_selector,
                    #[weak] credentials_token_field,
                    #[weak] credentials_token_name_field,
                    #[weak] credentials_token_username_field,
                    #[weak] selector_options,
                    #[weak] token_auth_switch,
                    move |_| {

                        if !test_connexion_created.get() {
                            connection_row.add_suffix(&connexion_indicator);
                            test_connexion_group.add(&connection_row);
                            preferences_dialog.set_content_height(-1);
                            test_connexion_created.set(true);
                        }

                        let ip = ip_field.text();
                        let username_field = credentials_username_field.text();
                        let realm_selected = credentials_type_selector.selected();
                        let realm = selector_options.string(realm_selected).unwrap();
                        let token_username_field = credentials_token_username_field.text();
                        let token_name = credentials_token_name_field.text();
                        let username = if token_auth_switch.is_active() {format!("{token_username_field}@{realm}!{token_name}")} else {format!("{username_field}@{realm}")};
                        let password = if token_auth_switch.is_active() {credentials_token_field.text()} else {credentials_password_field.text()};

                        connexion_indicator.set_visible_child_name("running");
                        let mode = if token_auth_switch.is_active() {ProxmoxAuthMode::Token} else {ProxmoxAuthMode::Credentials};
                        let task = runtime_handle.spawn(async move {
                            check_connexion(&ip, &username, &password, mode).await
                        });

                        let connexion_indicator_clone = connexion_indicator.clone();
                        let connection_row_clone = connection_row.clone();

                        gtk::glib::MainContext::default().spawn_local(async move {
                            match task.await {
                                Ok(result) => {
                                    match result {
                                        Ok(result) => {
                                            connexion_indicator_clone.set_visible_child_name("success");
                                            connection_row_clone.set_subtitle(&result);
                                        }
                                        Err(error) => {
                                            connection_row_clone.set_subtitle(&error.to_string());
                                            connexion_indicator_clone.set_visible_child_name("failed");
                                        }
                                    }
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

                preferences_page.add(&ip_group);
                if settings.boolean("server-mode") {
                    preferences_page.add(&credentials_token_group);
                } else {
                    preferences_page.add(&credentials_user_group);
                }
                preferences_page.add(&credentials_advanced_group);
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
