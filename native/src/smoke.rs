// Run only with a disposable data directory. The smoke test never signs in.
use super::*;

pub fn verify() {
    let mut phase = 0;
    let start = std::time::Instant::now();
    let mut since = start;
    glib::timeout_add_local(Duration::from_millis(250), move || {
        if start.elapsed().as_secs() > 30 {
            eprintln!("Smoke test timeout at phase {phase}");
            ui(|u| u.window.close());
            return glib::ControlFlow::Break;
        }
        if since.elapsed().as_millis() < 800 {
            return glib::ControlFlow::Continue;
        }
        let painted =
            ui(|u| u.picture.paintable().is_some() && u.loaded.borrow().contains(&u.active.get()));
        if !painted {
            return glib::ControlFlow::Continue;
        }
        match phase {
            0 => {
                let (w, h) = ui(|u| u.size.get());
                eprintln!(
                    "GTK content {w}x{h}, header height {}",
                    ui(|u| u.window.height() - h)
                );
                ui(|u| u.picker.popup());
            }
            1 => open("Test"),
            2 => open("default"),
            3 => {
                if ui(|u| u.views.borrow().len() == 2 && u.label.text() == "WhatsApp") {
                    eprintln!("PASS: painted both views, restored default, single GTK window");
                }
                ui(|u| u.window.close());
                return glib::ControlFlow::Break;
            }
            _ => unreachable!(),
        }
        phase += 1;
        since = std::time::Instant::now();
        glib::ControlFlow::Continue
    });
}
