use super::*;
use ksni::{
    blocking::{Handle, TrayMethods},
    menu::StandardItem,
    MenuItem,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

pub struct Indicator {
    online: Arc<AtomicBool>,
    accounts: Vec<(String, String)>,
    count: u32,
    visible: bool,
}
pub struct Tray {
    handle: Handle<Indicator>,
    online: Arc<AtomicBool>,
}
impl Tray {
    pub fn available(&self) -> bool {
        self.online.load(Ordering::Relaxed) && !self.handle.is_closed()
    }
}
fn dispatch(action: &'static str) {
    glib::idle_add_once(move || {
        if action == "Minimize to tray" {
            minimize();
            return;
        }
        if action != "Quit WhatsApp" {
            present()
        }
        if action != "Open WhatsApp" {
            menu::run(action)
        }
    });
}
impl ksni::Tray for Indicator {
    fn id(&self) -> String {
        APP_ID.into()
    }
    fn title(&self) -> String {
        if self.count > 0 {
            format!("WhatsApp ({})", self.count)
        } else {
            "WhatsApp".into()
        }
    }
    fn icon_name(&self) -> String {
        if self.count > 0 {
            ICON.into()
        } else {
            format!("{ICON}-symbolic")
        }
    }
    fn activate(&mut self, _x: i32, _y: i32) {
        dispatch("Open WhatsApp")
    }
    fn watcher_offline(&self, _reason: ksni::OfflineReason) -> bool {
        self.online.store(false, Ordering::Relaxed);
        glib::idle_add_once(|| {
            if ui(|u| !u.window.is_visible() && !u.closing.get()) {
                present()
            }
        });
        true
    }
    fn watcher_online(&self) {
        self.online.store(true, Ordering::Relaxed)
    }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        let action = |label: &'static str| {
            StandardItem {
                label: label.into(),
                activate: Box::new(move |_| dispatch(label)),
                ..Default::default()
            }
            .into()
        };
        let mut items = vec![];
        for (name, label) in &self.accounts {
            let key = name.clone();
            items.push(
                StandardItem {
                    label: label.replace('_', "__"),
                    activate: Box::new(move |_| {
                        let name = key.clone();
                        glib::idle_add_once(move || {
                            present();
                            open(&name)
                        });
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }
        let mut root = vec![action("Open WhatsApp"), MenuItem::Separator];
        if items.len() > 1 {
            items.extend([
                MenuItem::Separator,
                action("Add account…"),
                action("Manage accounts…"),
            ]);
            root.push(
                ksni::menu::SubMenu {
                    label: "Accounts".into(),
                    submenu: items,
                    ..Default::default()
                }
                .into(),
            );
        } else {
            root.extend([action("Add account…"), action("Manage accounts…")]);
        }
        if self.visible {
            root.extend([MenuItem::Separator, action("Minimize to tray")]);
        }
        root.extend([MenuItem::Separator, action("Quit WhatsApp")]);
        root
    }
}
pub fn sync() {
    ui(|u| {
        if u.closing.get() {
            return;
        }
        if !u.enabled("tray") || std::env::args().any(|s| s == "--no-tray") {
            if let Some(t) = u.tray.take() {
                t.handle.shutdown();
            }
            return;
        }
        let mut count = 0;
        let accounts: Vec<_> = u
            .names()
            .into_iter()
            .map(|name| {
                let n = u.unread(&name);
                count += n;
                let label = u.display(&name);
                (
                    name,
                    if n > 0 {
                        format!("{label} ({n})")
                    } else {
                        label
                    },
                )
            })
            .collect();
        let visible =
            u.window.is_visible() || u.detached.borrow().values().any(|v| v.window.is_visible());
        let mut tray = u.tray.borrow_mut();
        if let Some(t) = tray.as_ref() {
            t.handle.update(move |s| {
                s.visible = visible;
                s.accounts = accounts;
                s.count = count;
            });
        } else {
            let online = Arc::new(AtomicBool::new(true));
            let indicator = Indicator {
                online: online.clone(),
                visible,
                accounts,
                count,
            };
            match indicator.spawn() {
                Ok(handle) => *tray = Some(Tray { handle, online }),
                Err(e) => eprintln!("Tray unavailable: {e}"),
            }
        }
    })
}

pub fn present() {
    ui(|u| {
        if u.closing.get() {
            return;
        }
        if u.active.get() == 0 {
            if let Some(view) = u.detached.borrow().values().next() {
                view.window.present();
                return;
            }
        }
        u.window.present();
        u.picture.grab_focus();
    })
}
pub fn minimize() {
    ui(|u| {
        if !u.tray.borrow().as_ref().is_some_and(Tray::available) {
            return;
        }
        u.window.set_visible(false);
        for view in u.detached.borrow().values() {
            view.window.set_visible(false)
        }
    });
    sync()
}
pub fn can_hide() -> bool {
    ui(|u| u.enabled("close_to_tray") && u.tray.borrow().as_ref().is_some_and(Tray::available))
}
pub fn visibility(picture: &gtk::Picture) {
    picture.connect_unmap(|p| {
        glib::idle_add_local_once(sync);
        if let Some(h) = host() {
            h.was_hidden(1);
            h.set_focus(0)
        }
        p.set_paintable(gdk::Paintable::NONE);
    });
    picture.connect_map(|_| {
        glib::idle_add_local_once(sync);
        if let Some(h) = host() {
            h.was_hidden(0);
            h.was_resized();
            h.invalidate(PaintElementType::VIEW)
        }
    });
}
