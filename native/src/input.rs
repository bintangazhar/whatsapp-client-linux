use super::*;
use gdk::{Key, ModifierType as Mods};
fn flags(state: Mods) -> u32 {
    [
        (Mods::SHIFT_MASK, 2),
        (Mods::CONTROL_MASK, 4),
        (Mods::ALT_MASK, 8),
        (Mods::BUTTON1_MASK, 16),
        (Mods::BUTTON2_MASK, 32),
        (Mods::BUTTON3_MASK, 64),
    ]
    .into_iter()
    .filter_map(|(mask, n)| state.contains(mask).then_some(n))
    .sum()
}
pub fn target(id: Option<usize>) -> Option<BrowserHost> {
    match id {
        None => host(),
        Some(id) => UI
            .try_with(|slot| slot.get()?.views.borrow().get(&id)?.1.host())
            .ok()
            .flatten(),
    }
}
// Windowless Chromium can have a different clipboard backend from GTK.
// Commit the entire string as text so line breaks never become Enter presses.
fn paste(id: Option<usize>) {
    let id = id.unwrap_or_else(|| ui(|u| u.active.get()));
    let picture = ui(|u| {
        u.detached.borrow().get(&id).map(|v| v.picture.clone())
            .or_else(|| (u.active.get() == id).then(|| u.picture.clone()))
    });
    let Some(picture) = picture else { return };
    let clipboard = picture.clipboard();
    clipboard.read_text_async(gtk::gio::Cancellable::NONE, move |result| {
        if !picture.is_mapped() || !picture.has_focus() {
            return;
        }
        if !ui(|u| u.active.get() == id || u.detached.borrow().contains_key(&id)) {
            return;
        }
        let Some(h) = target(Some(id)) else { return };
        if let Ok(Some(text)) = result {
            h.set_focus(1);
            let selection = cef::Range { from: u32::MAX, to: u32::MAX };
            h.ime_commit_text(Some(&CefString::from(text.as_str())), Some(&selection), 0);
        } else if let Some(frame) = h.browser().and_then(|b| b.focused_frame()) {
            frame.paste();
        }
    });
}

// CEF expects Windows virtual keys for keydown/up. ASCII period (46) means Delete.
fn virtual_key(key: Key) -> i32 {
    match key {
        Key::Return | Key::KP_Enter => 13,
        Key::BackSpace => 8,
        Key::Delete => 46,
        Key::Tab | Key::ISO_Left_Tab => 9,
        Key::Escape => 27,
        Key::Left => 37,
        Key::Up => 38,
        Key::Right => 39,
        Key::Down => 40,
        Key::Home => 36,
        Key::End => 35,
        Key::Page_Up => 33,
        Key::Page_Down => 34,
        Key::Control_L | Key::Control_R => 17,
        Key::Shift_L | Key::Shift_R => 16,
        Key::KP_Decimal => 0x6E,
        Key::KP_Add => 0x6B,
        Key::KP_Subtract => 0x6D,
        Key::KP_Multiply => 0x6A,
        Key::KP_Divide => 0x6F,
        _ => match key.to_unicode().unwrap_or_default() {
            ch @ ('a'..='z' | 'A'..='Z' | '0'..='9' | ' ') => ch.to_ascii_uppercase() as i32,
            ')' => 0x30,
            '!' => 0x31,
            '@' => 0x32,
            '#' => 0x33,
            '$' => 0x34,
            '%' => 0x35,
            '^' => 0x36,
            '&' => 0x37,
            '*' => 0x38,
            '(' => 0x39,
            ';' | ':' => 0xBA,
            '=' | '+' => 0xBB,
            ',' | '<' => 0xBC,
            '-' | '_' => 0xBD,
            '.' | '>' => 0xBE,
            '/' | '?' => 0xBF,
            '`' | '~' => 0xC0,
            '[' | '{' => 0xDB,
            '\\' | '|' => 0xDC,
            ']' | '}' => 0xDD,
            '\'' | '"' => 0xDE,
            _ => 0,
        },
    }
}

#[test]
fn punctuation_uses_virtual_keys() {
    assert_eq!(virtual_key(Key::period), 0xBE);
    assert_eq!(virtual_key(Key::greater), 0xBE);
    assert_eq!(virtual_key(Key::Delete), 46);
    assert_eq!(virtual_key(Key::comma), 0xBC);
    assert_eq!(virtual_key(Key::slash), 0xBF);
    assert_eq!(virtual_key(Key::exclam), 0x31);
    assert_eq!(virtual_key(Key::a), 0x41);
}

pub(super) fn key_event(id: Option<usize>, key: Key, code: u32, state: Mods, down: bool) {
    let Some(h) = target(id) else { return };
    if key.to_lower() == Key::v
        && state.contains(Mods::CONTROL_MASK)
        && !state.intersects(Mods::SHIFT_MASK | Mods::ALT_MASK | Mods::SUPER_MASK)
    {
        if down {
            paste(id);
        }
        return;
    }
    let ch = key.to_unicode().unwrap_or_default();
    let mut event = KeyEvent {
        type_: if down {
            KeyEventType::RAWKEYDOWN
        } else {
            KeyEventType::KEYUP
        },
        native_key_code: code as i32,
        windows_key_code: virtual_key(key),
        modifiers: flags(state),
        ..Default::default()
    };
    h.send_key_event(Some(&event));
    if down
        && (!ch.is_control() || ch == '\r')
        && !state.intersects(Mods::CONTROL_MASK | Mods::ALT_MASK)
    {
        for c in ch.encode_utf16(&mut [0; 2]) {
            event.type_ = KeyEventType::CHAR;
            event.character = *c;
            event.unmodified_character = *c;
            event.windows_key_code = *c as i32;
            h.send_key_event(Some(&event));
        }
    }
}
fn pointer(id: Option<usize>, x: f64, y: f64, state: Mods) -> MouseEvent {
    let scale = density(id);
    MouseEvent {
        x: (x * scale) as i32,
        y: (y * scale) as i32,
        modifiers: flags(state),
    }
}
fn click(id: Option<usize>, g: &gtk::GestureClick, n: i32, x: f64, y: f64, up: i32) {
    let button = match g.current_button() {
        1 => MouseButtonType::LEFT,
        2 => MouseButtonType::MIDDLE,
        3 => MouseButtonType::RIGHT,
        _ => return,
    };
    if let Some(h) = target(id) {
        if up == 0 {
            if let Some(widget) = g.widget() {
                widget.grab_focus();
            }
            h.set_focus(1)
        }
        h.send_mouse_click_event(
            Some(&pointer(id, x, y, g.current_event_state())),
            button,
            up,
            n.clamp(1, 3),
        )
    }
}
pub fn bind(view: &gtk::Picture, id: Option<usize>) {
    let motion = gtk::EventControllerMotion::new();
    let pos = std::rc::Rc::new(Cell::new((0., 0.)));
    let last = pos.clone();
    motion.connect_motion(move |c, x, y| {
        last.set((x, y));
        if let Some(h) = target(id) {
            h.send_mouse_move_event(Some(&pointer(id, x, y, c.current_event_state())), 0)
        }
    });
    motion.connect_leave(move |_| {
        if let Some(h) = target(id) {
            h.send_mouse_move_event(Some(&MouseEvent::default()), 1)
        }
    });
    view.add_controller(motion);
    let gesture = gtk::GestureClick::new();
    gesture.set_button(0);
    gesture.connect_pressed(move |g, n, x, y| click(id, g, n, x, y, 0));
    gesture.connect_released(move |g, n, x, y| click(id, g, n, x, y, 1));
    view.add_controller(gesture);
    let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
    scroll.connect_scroll(move |c, dx, dy| {
        let (x, y) = pos.get();
        let scale = density(id) * if c.unit() == gdk::ScrollUnit::Wheel {
            100.
        } else {
            1.
        };
        if let Some(h) = target(id) {
            h.send_mouse_wheel_event(
                Some(&pointer(id, x, y, c.current_event_state())),
                (-dx * scale) as i32,
                (-dy * scale) as i32,
            )
        }
        glib::Propagation::Stop
    });
    view.add_controller(scroll);
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, k, c, s| {
        key_event(id, k, c, s, true);
        glib::Propagation::Stop
    });
    keys.connect_key_released(move |_, k, c, s| key_event(id, k, c, s, false));
    view.add_controller(keys);
    let focus = gtk::EventControllerFocus::new();
    focus.connect_enter(move |_| {
        if let Some(h) = target(id) {
            h.set_focus(1)
        }
    });
    focus.connect_leave(move |_| {
        if let Some(h) = target(id) {
            h.set_focus(0)
        }
    });
    view.add_controller(focus)
}

wrap_context_menu_handler! {
    pub struct ContextMenu {id:usize}
    impl ContextMenuHandler {
        fn run_context_menu(
            &self, _browser: Option<&mut Browser>, _frame: Option<&mut Frame>,
            params: Option<&mut ContextMenuParams>, model: Option<&mut MenuModel>,
            callback: Option<&mut RunContextMenuCallback>,
        ) -> i32 {
            let (Some(params), Some(model), Some(callback)) = (params, model, callback) else {
                return 0;
            };
            let picture = ui(|u| {
                u.detached.borrow().get(&self.id).map(|v| v.picture.clone())
                    .or_else(|| (u.active.get() == self.id).then(|| u.picture.clone()))
            });
            let Some(picture) = picture.filter(|p| p.is_mapped()) else { return 0 };
            show_menu(&picture, self.id, params, model, callback.clone())
        }
    }
}

fn show_menu(
    picture: &gtk::Picture,
    id: usize,
    params: &ContextMenuParams,
    model: &MenuModel,
    callback: RunContextMenuCallback,
) -> i32 {
    let scale = density(Some(id));
    let menu = gtk::Popover::builder().has_arrow(false).build();
    let items = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let selected = std::rc::Rc::new(Cell::new(None));
    // The model and parameters are valid only during run_context_menu.
    for index in 0..model.count() {
        if model.is_visible_at(index) == 0 || model.type_at(index) != MenuItemType::COMMAND {
            continue;
        }
        let command = model.command_id_at(index);
        let label = CefString::from(&model.label_at(index)).to_string().replace('&', "");
        let button = gtk::Button::with_label(&label);
        if command == MenuId::PASTE.get_raw() as i32 {
            button.set_widget_name("paste");
        }
        button.add_css_class("flat");
        button.set_sensitive(model.is_enabled_at(index) != 0
            || (command == MenuId::PASTE.get_raw() as i32 && params.is_editable() != 0
                && picture.clipboard().formats().contains_type(String::static_type())));
        let choice = selected.clone();
        let popup = menu.downgrade();
        button.connect_clicked(move |_| {
            if let Some(menu) = popup.upgrade() {
                choice.set(Some(command));
                menu.popdown();
            }
        });
        items.append(&button);
    }
    if items.first_child().is_none() {
        return 0;
    }
    menu.set_child(Some(&items));
    menu.set_parent(picture);
    menu.set_pointing_to(Some(&gdk::Rectangle::new(
        (params.xcoord() as f64 / scale).round() as i32,
        (params.ycoord() as f64 / scale).round() as i32,
        1, 1,
    )));
    menu.connect_closed(move |menu| {
        if let Some(command) = selected.take() {
            if let Some(parent) = menu.parent() {
                parent.grab_focus();
            }
            if command == MenuId::PASTE.get_raw() as i32 {
                callback.cancel();
                glib::idle_add_local_once(move || paste(Some(id)));
            } else {
                callback.cont(command, EventFlags::default());
            }
        } else {
            callback.cancel();
        }
        menu.unparent();
    });
    menu.popup();
    1
}
