// Run only with a disposable data directory. The smoke test never signs in.
use super::*;

pub fn verify() {
    let mut phase = -6;
    // Opt in only on a disposable display. This replaces its clipboard.
    let paste_test = std::env::var_os("WA_TEST_PASTE").is_some();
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
            -6 => {
                let js = r#"
                    const probe = document.createElement('div');
                    probe.contentEditable = 'true';
                    probe.oninput = () => {
                        if (probe.textContent === 'Paste café 🌻') document.title = '(713) paste ok';
                    };
                    // Require the same composer paste path for a native drop and Ctrl+V.
                    // A bare DOM drop is insufficient to open a chat attachment preview.
                    let batches = 0;
                    let marker = '(711) ready';
                    const mark = text => document.title = marker = text;
                    probe.onpaste = async e => {
                        e.preventDefault();
                        e.stopPropagation();
                        const [a, b] = e.clipboardData.files;
                        if (a?.type === 'image/png') {
                            const bitmap = await createImageBitmap(a);
                            if (bitmap.width === 2 && bitmap.height === 1)
                                mark('(714) image ok');
                        } else if (a?.name === 'test one.txt' && b?.name === 'dua.txt' &&
                            await a.text() === 'one' && await b.text() === 'two') {
                            mark(++batches === 1 ? '(715) files ok' : '(716) pasted');
                        }
                    };
                    probe.id = 'paste-probe';
                    probe.style = 'position:fixed;inset:0;width:100vw;height:100vh;z-index:2147483647';
                    const footer = document.createElement('footer');
                    document.body.prepend(footer);
                    footer.append(probe);
                    probe.focus();
                    mark(marker);
                "#;
                let js = if std::env::var_os("WA_TEST_ATTACHMENTS").is_some() {
                    format!("{js}\nsetInterval(() => document.title = marker, 200);")
                } else {
                    js.to_owned()
                };
                browser().unwrap().main_frame().unwrap().execute_java_script(
                    Some(&CefString::from(js.as_str())), None, 1,
                );
            }
            -5 if std::env::var_os("WA_TEST_ATTACHMENTS").is_some() => {
                if !ui(|u| u.counts.borrow().get(&u.active.get()) == Some(&711)) {
                    return glib::ControlFlow::Continue;
                }
                ui(|u| u.picture.grab_focus());
                let texture = gdk::MemoryTexture::new(
                    2, 1, gdk::MemoryFormat::R8g8b8a8,
                    &glib::Bytes::from_static(&[255, 0, 0, 255, 0, 0, 255, 255]), 8,
                );
                ui(|u| u.picture.clipboard().set_texture(&texture));
                input::key_event(None, gdk::Key::v, 55, gdk::ModifierType::CONTROL_MASK, true);
                phase = 10;
                since = std::time::Instant::now();
                return glib::ControlFlow::Continue;
            }
            -5 => {
                let event = MouseEvent { x: 50, y: 50, ..Default::default() };
                for up in [0, 1] {
                    host().unwrap().send_mouse_click_event(Some(&event), MouseButtonType::RIGHT, up, 1);
                }
            }
            -4 => {
                let popup = ui(|u| u.picture.first_child())
                    .and_then(|w| w.downcast::<gtk::Popover>().ok());
                let Some(popup) = popup else { return glib::ControlFlow::Continue };
                if !popup.is_mapped() { return glib::ControlFlow::Continue; }
                let items = popup.child().unwrap();
                let mut buttons = std::iter::successors(items.first_child(), |w| w.next_sibling());
                let button = buttons.find(|w| w.widget_name() == "paste" && w.is_mapped()).unwrap();
                if paste_test {
                    assert!(button.is_sensitive(), "Paste disabled");
                    ui(|u| u.picture.clipboard().set_text("Paste café 🌻"));
                    button.downcast::<gtk::Button>().unwrap().emit_clicked();
                } else {
                    popup.popdown();
                    browser().unwrap().main_frame().unwrap().execute_java_script(
                        Some(&CefString::from("probe.remove()")), None, 1,
                    );
                    eprintln!("PASS: right-click on editable field offers Paste");
                    phase = -1;
                }
            }
            -3 | -1 => {
                // The title handler exposes the success marker as an unread count.
                if !ui(|u| u.counts.borrow().get(&u.active.get()) == Some(&713)) {
                    return glib::ControlFlow::Continue;
                }
                if phase == -1 {
                    eprintln!("PASS: Ctrl+V inserted clipboard text");
                    menu::quit();
                    return glib::ControlFlow::Break;
                }
                eprintln!("PASS: menu inserted clipboard text");
                browser().unwrap().main_frame().unwrap().execute_java_script(
                    Some(&CefString::from("probe.textContent=''; probe.focus(); document.title='empty'")), None, 1,
                );
            }
            -2 => {
                assert!(ui(|u| u.counts.borrow().get(&u.active.get()) != Some(&713)));
                ui(|u| u.picture.clipboard().set_text("Paste café 🌻"));
                input::key_event(None, gdk::Key::v, 55, gdk::ModifierType::CONTROL_MASK, true);
            }
            10 => {
                if !ui(|u| u.counts.borrow().get(&u.active.get()) == Some(&714)) {
                    return glib::ControlFlow::Continue;
                }
                eprintln!("PASS: pasted PNG decoded in editable field");
                let files = [("test one.txt", "one"), ("dua.txt", "two")].map(|(name, text)| {
                    let path = ui(|u| u.root.join(name));
                    std::fs::write(&path, text).unwrap();
                    gtk::gio::File::for_path(path)
                });
                if std::env::var_os("WA_EXTERNAL_DROP").is_some() {
                    eprintln!("Ready for external drop in {}", ui(|u| u.root.display().to_string()));
                    phase = 11;
                    return glib::ControlFlow::Continue;
                }
                let list = gdk::FileList::from_array(&files);
                let controllers = ui(|u| u.picture.observe_controllers());
                let drop = controllers.iter::<glib::Object>()
                    .find_map(|c| c.ok()?.downcast::<gtk::DropTarget>().ok()).unwrap();
                let value = glib::BoxedValue(list.to_value());
                assert!(drop.emit_by_name::<bool>("drop", &[&value, &50.0f64, &50.0f64]));
            }
            11 => {
                if !ui(|u| u.counts.borrow().get(&u.active.get()) == Some(&715)) {
                    return glib::ControlFlow::Continue;
                }
                eprintln!("PASS: Chromium read both dropped files");
                let files = ["test one.txt", "dua.txt"].map(|name|
                    gtk::gio::File::for_path(ui(|u| u.root.join(name))));
                let uris = files.map(|file| file.uri().to_string()).join("\r\n");
                let (mime, contents) = if std::env::var_os("WA_TEST_GNOME").is_some() {
                    ("x-special/gnome-copied-files", format!("copy\n{}", uris.replace('\r', "")))
                } else {
                    ("text/uri-list", uris)
                };
                let provider = gdk::ContentProvider::for_bytes(
                    mime, &glib::Bytes::from_owned(contents.into_bytes()));
                ui(|u| u.picture.clipboard().set_content(Some(&provider)).unwrap());
                input::key_event(None, gdk::Key::v, 55, gdk::ModifierType::CONTROL_MASK, true);
            }
            12 => {
                if !ui(|u| u.counts.borrow().get(&u.active.get()) == Some(&716)) {
                    return glib::ControlFlow::Continue;
                }
                eprintln!("PASS: pasted two files from clipboard");
                menu::quit();
                return glib::ControlFlow::Break;
            }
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
