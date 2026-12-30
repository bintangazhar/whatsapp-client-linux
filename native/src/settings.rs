use super::*;
use std::fs;
impl Ui {
    pub fn current(&self) -> Option<String> {
        self.views
            .borrow()
            .get(&self.active.get())
            .map(|v| v.0.clone())
    }
    pub fn enabled(&self, key: &str) -> bool {
        self.prefs
            .boolean("settings", key)
            .unwrap_or(!matches!(key, "borderless" | "autostart" | "economy"))
    }
    pub fn display(&self, name: &str) -> String {
        self.prefs
            .string("names", name)
            .map(|s| s.to_string())
            .unwrap_or_else(|_| {
                if name == "default" {
                    "WhatsApp".into()
                } else {
                    name.into()
                }
            })
    }
    pub fn save(&self) {
        if let Err(err) = self.prefs.save_to_file(self.root.join("settings.ini")) {
            eprintln!("Could not save settings: {err}")
        }
    }
    pub fn unread(&self, name: &str) -> u32 {
        self.views
            .borrow()
            .iter()
            .find(|(_, v)| v.0 == name)
            .and_then(|(id, _)| self.counts.borrow().get(id).copied())
            .unwrap_or_default()
    }
    pub fn names(&self) -> Vec<String> {
        let mut names = vec!["default".to_string()];
        if let Ok(entries) = fs::read_dir(&self.root) {
            for e in entries.flatten() {
                let file = e.file_name();
                if let Some(name) = file.to_str().and_then(|s| s.strip_prefix("WA-")) {
                    if name != "default"
                        && valid_name(name)
                        && e.file_type().is_ok_and(|t| t.is_dir())
                    {
                        names.push(name.into())
                    }
                }
            }
        }
        names[1..].sort();
        names
    }
}

fn account_separator() -> gtk::Separator {
    let line = gtk::Separator::new(gtk::Orientation::Horizontal);
    line.set_opacity(0.55);
    line.set_margin_top(2);
    line.set_margin_bottom(2);
    line.set_margin_start(10);
    line.set_margin_end(10);
    line
}

fn add_account_button() -> gtk::Button {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let label = gtk::Label::new(Some("Add account…"));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    row.append(&label);

    row.append(&gtk::Image::from_icon_name("list-add-symbolic"));

    let button = gtk::Button::new();
    button.set_child(Some(&row));
    button.add_css_class("flat");
    button.set_hexpand(true);
    button
}

pub fn refresh() {
    ui(|u| {
        while let Some(child) = u.list.first_child() {
            u.list.remove(&child)
        }
        for name in u.names() {
            add_row(&name)
        }
        let add = add_account_button();
        add.connect_clicked(|_| {
            ui(|u| u.picker.popdown());
            add_account()
        });
        u.list.append(&account_separator());
        u.list.append(&add);
        if let Some(name) = u.current() {
            u.label.set_label(&u.display(&name))
        }
        u.update_badge();
    });
    tray::sync()
}
fn autostart(on: bool) -> std::io::Result<()> {
    let dir = glib::user_config_dir().join("autostart");
    let path = dir.join("com.whatsapp.desktop");
    if on {
        fs::create_dir_all(&dir)?;
        let exe = std::env::current_exe()?;
        let cmd = exe
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('%', "%%")
            .replace('$', "\\$")
            .replace('`', "\\`");
        fs::write(path,format!("[Desktop Entry]\nType=Application\nName=WhatsApp\nExec=\"{cmd}\" --start-in-tray\nIcon={ICON}\n"))?
    } else if path.exists() {
        fs::remove_file(path)?
    }
    Ok(())
}
fn toggle(group: &adw::PreferencesGroup, title: &str, subtitle: &str, key: &'static str) {
    let row = adw::SwitchRow::builder()
        .title(title)
        .subtitle(subtitle)
        .active(ui(|u| u.enabled(key)))
        .build();
    row.connect_active_notify(move |row| {
        ui(|u| {
            if row.is_active() == u.enabled(key) {
                return;
            }
            if key == "autostart" && autostart(row.is_active()).is_err() {
                row.set_active(!row.is_active());
                return;
            }
            u.prefs.set_boolean("settings", key, row.is_active());
            u.save();
            if key == "tray" {
                tray::sync()
            }
            if key == "title_badge" {
                u.update_badge()
            }
        })
    });
    group.add(&row)
}
fn rename(name: String) {
    let win = adw::Window::builder()
        .transient_for(&ui(|u| u.window.clone()))
        .title("Rename account")
        .modal(true)
        .default_width(340)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    let entry = gtk::Entry::builder()
        .text(ui(|u| u.display(&name)))
        .max_length(60)
        .activates_default(true)
        .build();
    let save = gtk::Button::with_label("Save");
    save.add_css_class("suggested-action");
    let form = gtk::Box::new(gtk::Orientation::Vertical, 10);
    form.set_margin_top(16);
    form.set_margin_start(16);
    form.set_margin_end(16);
    form.set_margin_bottom(16);
    form.append(&entry);
    form.append(&save);
    toolbar.set_content(Some(&form));
    win.set_content(Some(&toolbar));
    win.set_default_widget(Some(&save));
    let weak = win.downgrade();
    save.connect_clicked(move |_| {
        ui(|u| {
            let label = entry.text().trim().to_string();
            if !valid_name(&label)
                || u.names()
                    .iter()
                    .any(|n| n != &name && u.display(n) == label)
            {
                entry.add_css_class("error");
                return;
            }
            u.prefs.set_string("names", &name, &label);
            u.save();
            refresh();
            if let Some(w) = weak.upgrade() {
                w.close()
            }
        })
    });
    win.present()
}
pub fn remove(name: String, remove: bool) {
    let label = ui(|u| u.display(&name));
    let title = if remove {
        "Remove account"
    } else {
        "Clear login data"
    };
    let prompt=gtk::AlertDialog::builder().modal(true).message(format!("{title} for {label}?"))
        .detail("WhatsApp will quit and delete this local profile. Other profiles are kept. You will need to link this account again.")
        .buttons(["Cancel",title]).cancel_button(0).default_button(0).build();
    prompt.choose(
        Some(&ui(|u| u.window.clone())),
        gtk::gio::Cancellable::NONE,
        move |result| {
            if matches!(result, Ok(1)) {
                ui(|u| {
                    u.delete.replace(Some((name, remove)));
                });
                menu::quit()
            }
        },
    );
}
pub fn cleanup() {
    ui(|u| {
        if let Some((name, remove)) = u.delete.take() {
            let path = u.root.join(format!("WA-{name}"));
            if !valid_name(&name) || path.is_symlink() {
                return;
            }
            if let Err(err) = fs::remove_dir_all(&path) {
                eprintln!("Could not clear profile: {err}");
                return;
            }
            if remove {
                let _ = u.prefs.remove_key("names", &name);
                u.save()
            } else {
                let _ = fs::create_dir(path);
            }
        }
    })
}
pub fn dialog(privacy: bool) {
    let win = adw::PreferencesWindow::builder()
        .modal(true)
        .transient_for(&ui(|u| u.window.clone()))
        .title(if privacy {
            "Privacy permissions"
        } else {
            "WhatsApp accounts"
        })
        .default_width(540)
        .default_height(610)
        .build();
    let page = adw::PreferencesPage::new();
    win.add(&page);
    let group = |title: &str| {
        let g = adw::PreferencesGroup::builder().title(title).build();
        page.add(&g);
        g
    };
    if privacy {
        let g = group("Allow WhatsApp Web to request access");
        for (title, key) in [
            ("Camera", "camera"),
            ("Microphone", "microphone"),
            ("Notifications", "notifications"),
            ("Location", "location"),
        ] {
            toggle(&g, title, "", key);
        }
        g.set_description(Some(
            "Changes apply to new requests. Restart to end existing access.",
        ));
    } else {
        let g = group("System tray");
        toggle(
            &g,
            "Show tray icon",
            "GNOME requires AppIndicator support",
            "tray",
        );
        toggle(
            &g,
            "Close window to tray",
            "Keep WhatsApp running when the tray is available",
            "close_to_tray",
        );
        toggle(
            &g,
            "Start in tray at login",
            "Show the window if the tray is unavailable",
            "autostart",
        );
        let g = group("Window");
        toggle(&g, "Show unread badge in title bar", "", "title_badge");
        toggle(&g,"Release inactive accounts","When switching, close the previous account. Calls and notifications for it stop until reopened.","economy");
        let g = group("Accounts");
        let account_list = gtk::Box::new(gtk::Orientation::Vertical, 2);
        g.add(&account_list);
        for name in ui(|u| u.names()) {
            let row = adw::ActionRow::builder()
                .title(ui(|u| u.display(&name)))
                .build();
            let count = ui(|u| u.unread(&name));
            if count > 0 {
                row.set_subtitle(&format!("{count} unread"))
            }
            for (icon, title) in [
                ("document-edit-symbolic", "Rename"),
                (ICON, "Open"),
                ("window-new-symbolic", "Open in new window"),
                ("user-trash-symbolic", "Remove"),
            ] {
                let button = gtk::Button::builder()
                    .icon_name(icon)
                    .tooltip_text(title)
                    .valign(gtk::Align::Center)
                    .build();
                button.add_css_class("flat");
                if title == "Remove" && name == "default" {
                    button.set_tooltip_text(Some("Clear login data"))
                }
                let weak = win.downgrade();
                let name = name.clone();
                button.connect_clicked(move |_| {
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                    match title {
                        "Open" => open(&name),
                        "Rename" => rename(name.clone()),
                        "Remove" => remove(name.clone(), name != "default"),
                        _ => detached::show(&name),
                    }
                });
                row.add_suffix(&button)
            }
            account_list.append(&row);
        }
        let add = add_account_button();
        add.set_margin_start(2);
        add.set_margin_end(11);
        let weak = win.downgrade();
        add.connect_clicked(move |_| {
            if let Some(w) = weak.upgrade() {
                w.close()
            }
            add_account()
        });
        account_list.append(&account_separator());
        account_list.append(&add);
    }
    win.present()
}
