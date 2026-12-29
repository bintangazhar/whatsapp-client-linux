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
fn key_event(id: Option<usize>, key: Key, code: u32, state: Mods, down: bool) {
    let Some(h) = target(id) else { return };
    let ch = key.to_unicode().unwrap_or_default();
    let vk = match key {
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
        _ => ch.to_ascii_uppercase() as i32,
    };
    let mut event = KeyEvent {
        type_: if down {
            KeyEventType::RAWKEYDOWN
        } else {
            KeyEventType::KEYUP
        },
        native_key_code: code as i32,
        windows_key_code: vk,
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
