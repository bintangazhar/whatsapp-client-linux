// Run only with a disposable data directory. The smoke test never signs in.
use super::*;

pub fn verify() {
    let mut phase = 0;
    let start = std::time::Instant::now();
    let mut since = start;
    glib::timeout_add_local(Duration::from_millis(250), move || {
        if start.elapsed().as_secs() > 43 {
            eprintln!("Smoke test timeout at phase {phase}");
            menu::quit();
            return glib::ControlFlow::Break;
        }
        if since.elapsed().as_millis() < 800 {
            return glib::ControlFlow::Continue;
        }
        let painted =
            ui(|u| u.picture.paintable().is_some() && u.loaded.borrow().contains(&u.active.get()));
        if !painted || ui(|u| u.pending.get()) {
            return glib::ControlFlow::Continue;
        }
        match phase {
            0 => {
                let (w, h) = ui(|u| u.size.get());
                let ready = ui(|u| {
                    let frame = u.picture.paintable().unwrap();
                    let scale = u.scale.get();
                    eprintln!("Frame {}x{}, viewport {w}x{h} at {scale}x", frame.intrinsic_width(), frame.intrinsic_height());
                    (frame.intrinsic_width() as f32 - w as f32 * scale).abs() <= 1.0
                        && (frame.intrinsic_height() as f32 - h as f32 * scale).abs() <= 1.0
                });
                if !ready {
                    return glib::ControlFlow::Continue;
                }
                eprintln!(
                    "GTK content {w}x{h}, header height {}",
                    ui(|u| u.window.height() - h)
                );
                ui(|u| u.picker.popup());
            }
            1 => open("Test"),
            2 => open("default"),
            3 => {
                if tray::can_hide() {
                    ui(|u| u.window.close());
                    assert!(ui(
                        |u| !u.window.is_visible() && u.picture.paintable().is_none()
                    ));
                    eprintln!("PASS: tray hide released the frame");
                    tray::present();
                }
            }
            4 => {
                eprintln!("Accounts {}, active {:?}", ui(|u| u.views.borrow().len()), ui(|u| u.current()));
                assert!(ui(
                    |u| u.views.borrow().len() == 2 && u.label.text() == "WhatsApp"
                ));
                eprintln!("PASS: painted both views, restored default, single GTK window");
                detached::show("Test");
            }
            5 => {
                let win = ui(|u| {
                    u.detached
                        .borrow()
                        .values()
                        .next()
                        .map(|v| v.window.clone())
                })
                .unwrap();
                win.close();
            }
            6 => {
                assert!(ui(
                    |u| u.detached.borrow().is_empty() && u.current().as_deref() == Some("Test")
                ));
                eprintln!("PASS: detached and rejoined account");
                menu::run("Manage accounts…");
            }
            7 => {
                for win in gtk::Window::list_toplevels() {
                    if let Some(dialog) = win.downcast_ref::<adw::PreferencesWindow>() {
                        dialog.close()
                    }
                }
                menu::run("Privacy permissions");
            }
            8 => {
                for win in gtk::Window::list_toplevels() {
                    if let Some(dialog) = win.downcast_ref::<adw::PreferencesWindow>() {
                        dialog.close()
                    }
                }
                ui(|u| u.prefs.set_boolean("settings", "economy", true));
                open("default");
            }
            9 => {
                if ui(|u| u.views.borrow().len() != 1) {
                    return glib::ControlFlow::Continue;
                }
                eprintln!("PASS: released inactive account");
                menu::quit();
                return glib::ControlFlow::Break;
            }
            _ => unreachable!(),
        }

        phase += 1;
        since = std::time::Instant::now();
        glib::ControlFlow::Continue
    });
}
