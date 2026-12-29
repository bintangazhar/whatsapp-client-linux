use super::*;
use gtk::gio;
const ITEMS: &[(&str, &[&str])] = &[
    ("Back", &["<Alt>Left"]),
    ("Forward", &["<Alt>Right"]),
    ("Reload", &["<Control>r"]),
    ("Hard reload (bypass cache)", &["<Control><Shift>r"]),
    ("Zoom in", &["<Control>plus", "<Control>equal"]),
    ("Zoom out", &["<Control>minus"]),
    ("Reset zoom", &["<Control>0"]),
    ("Full screen (F11)", &["F11"]),
    (
        "Borderless mode (hide header & border)",
        &["<Control><Shift>b"],
    ),
    ("Add account…", &[]),
    ("Manage accounts…", &["<Control>period"]),
    ("Privacy permissions", &[]),
    ("Log out / clear login data (this account)", &[]),
    ("About", &[]),
    ("Quit WhatsApp", &["<Control>q"]),
];
pub fn bind(window: &adw::Window, btn: &gtk::MenuButton) {
    let menu = gio::Menu::new();
    let group = gio::SimpleActionGroup::new();
    let keys = gtk::ShortcutController::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    for (index, &(title, accels)) in ITEMS
        .iter()
        .chain(std::iter::once(&("Home", &["<Control>Home"][..])))
        .enumerate()
    {
        let id = format!("item{index}");
        let action = gio::SimpleAction::new(&id, None);
        action.connect_activate(move |_, _| run(title));
        group.add_action(&action);
        let name = format!("wa.{id}");
        if title != "Home" {
            if title == "Quit WhatsApp" {
                let section = gio::Menu::new();
                section.append(Some(title), Some(&name));
                menu.append_section(None, &section);
            } else {
                menu.append(Some(title), Some(&name));
            }
        }
        for accel in accels {
            let (key, mods) = gtk::accelerator_parse(*accel).unwrap();
            keys.add_shortcut(gtk::Shortcut::new(
                Some(gtk::KeyvalTrigger::new(key, mods)),
                Some(gtk::NamedAction::new(&name)),
            ));
        }
    }
    window.insert_action_group("wa", Some(&group));
    window.add_controller(keys);
    btn.set_menu_model(Some(&menu));
}
pub fn run(action: &str) {
    ui(|u| match action {
        "Add account…" => add_account(),
        "Manage accounts…" => settings::dialog(false),
        "Privacy permissions" => settings::dialog(true),
        "Quit WhatsApp" => quit(),
        "About" => adw::AboutWindow::builder()
            .application_name("WhatsApp")
            .application_icon(ICON)
            .version(env!("CARGO_PKG_VERSION"))
            .developer_name("Bintang Azhar")
            .comments("Unofficial Linux client for WhatsApp Web")
            .website("https://github.com/bintangazhar/whatsapp-client-linux")
            .transient_for(&u.window)
            .modal(true)
            .build()
            .present(),
        "Full screen (F11)" => {
            if u.window.is_fullscreen() {
                u.window.unfullscreen()
            } else {
                u.window.fullscreen()
            }
        }
        "Borderless mode (hide header & border)" => {
            let on = u.header.is_visible();
            u.header.set_visible(!on);
            u.window.set_decorated(!on);
            u.prefs.set_boolean("settings", "borderless", on);
            u.save()
        }
        "Log out / clear login data (this account)" => {
            if let Some(name) = u.current() {
                settings::remove(name, false)
            }
        }
        _ => {
            if let Some(b) = browser() {
                match action {
                    "Back" => b.go_back(),
                    "Forward" => b.go_forward(),
                    "Reload" => b.reload(),
                    "Hard reload (bypass cache)" => b.reload_ignore_cache(),
                    "Home" => {
                        if let Some(frame) = b.main_frame() {
                            frame.load_url(Some(&CefString::from("https://web.whatsapp.com/")))
                        }
                    }
                    "Zoom in" | "Zoom out" | "Reset zoom" => {
                        if let Some(h) = b.host() {
                            let id = ui(|u| {
                                let id = u.active.get();
                                let mut zoom = u.zoom.borrow_mut();
                                let level = zoom.entry(id).or_default();
                                *level = match action {
                                    "Zoom in" => *level + 0.5,
                                    "Zoom out" => *level - 0.5,
                                    _ => 0.0,
                                }.clamp(-4., 5.);
                                id
                            });
                            apply_zoom(&h, id);
                        }
                    }
                    _ => {}
                }
            }
        }
    });
}
pub fn quit() {
    ui(|u| {
        if u.closing.replace(true) {
            return;
        }
        u.prefs
            .set_integer("window", "width", u.window.default_width());
        u.prefs
            .set_integer("window", "height", u.window.default_height());
        u.prefs
            .set_boolean("window", "maximized", u.window.is_maximized());
        u.save();
        let views = u.views.borrow().clone();
        for (_, (_, b)) in views {
            if let Some(h) = b.host() {
                h.close_browser(1)
            }
        }
        if !u.pending.get() && u.views.borrow().is_empty() {
            u.loop_.quit()
        }
    });
}
#[test]
fn legacy_menu() {
    assert_eq!(ITEMS.len(), 15);
    assert_eq!(ITEMS.last().unwrap().0, "Quit WhatsApp");
}
