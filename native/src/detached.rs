use super::*;
pub struct View {
    pub window: adw::Window,
    pub picture: gtk::Picture,
    pub size: Cell<(i32, i32)>,
    pub scale: Cell<f32>,
}
pub fn show(name: &str) {
    ui(|u| {
        if u.pending.get() {
            return;
        }
        let id = u
            .views
            .borrow()
            .iter()
            .find(|(_, v)| v.0 == name)
            .map(|(i, _)| *i);
        if let Some(id) = id {
            if let Some(view) = u.detached.borrow().get(&id) {
                view.window.present();
                return;
            }
            let win = adw::Window::builder()
                .title(u.display(name))
                .default_width(900)
                .default_height(680)
                .build();
            win.set_application(u.window.application().as_ref());
            let toolbar = adw::ToolbarView::new();
            toolbar.add_top_bar(&adw::HeaderBar::new());
            let picture = gtk::Picture::builder()
                .content_fit(gtk::ContentFit::Fill)
                .can_shrink(true)
                .focusable(true)
                .hexpand(true)
                .vexpand(true)
                .build();
            input::bind(&picture, Some(id));
            picture.connect_unmap(move |p| {
                if let Some(h) = input::target(Some(id)) {
                    if ui(|u| u.detached.borrow().contains_key(&id)) {
                        h.was_hidden(1)
                    }
                }
                p.set_paintable(gdk::Paintable::NONE);
            });
            picture.connect_map(move |_| {
                if let Some(h) = input::target(Some(id)) {
                    h.was_hidden(0);
                    apply_zoom(&h, id);
                    h.was_resized();
                    h.invalidate(PaintElementType::VIEW)
                }
            });
            toolbar.set_content(Some(&picture));
            win.set_content(Some(&toolbar));
            win.connect_close_request(move |_| {
                ui(|u| {
                    u.detached.borrow_mut().remove(&id);
                    if !u.closing.get() {
                        if u.active.get() == id {
                            u.active.set(0)
                        }
                        let name = u.views.borrow().get(&id).map(|v| v.0.clone());
                        if let Some(name) = name {
                            open(&name);
                            tray::present()
                        }
                    }
                });
                glib::Propagation::Proceed
            });
            u.detached.borrow_mut().insert(
                id,
                View {
                    window: win.clone(),
                    picture: picture.clone(),
                    scale: Cell::new(1.0),
                    size: Cell::new((900, 634)),
                },
            );
            if u.active.get() == id {
                u.active.set(0);
                u.picture.set_paintable(gdk::Paintable::NONE);
                let other = u.names().into_iter().find(|n| n != name && !is_detached(n));
                if let Some(other) = other {
                    open(&other)
                } else {
                    u.window.set_visible(false)
                }
            }
            win.present();
            picture.grab_focus();
            if let Some(h) = input::target(Some(id)) {
                h.was_hidden(0);
                apply_zoom(&h, id);
                h.was_resized();
                h.invalidate(PaintElementType::VIEW)
            }
        } else {
            u.detach_next.set(true);
            open(name)
        }
    })
}
pub fn is_detached(name: &str) -> bool {
    ui(|u| {
        u.views
            .borrow()
            .iter()
            .any(|(id, v)| v.0 == name && u.detached.borrow().contains_key(id))
    })
}
pub fn resize() {
    ui(|u| {
        for (id, view) in u.detached.borrow().iter() {
            resize_view(&view.picture, &view.size, &view.scale, *id, || input::target(Some(*id)));
        }
    })
}
