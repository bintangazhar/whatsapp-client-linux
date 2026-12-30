use adw::prelude::*;
use cef::*;
use gtk::{gdk, glib};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    path::PathBuf,
    time::Duration,
};
mod detached;
mod handlers;
mod input;
mod menu;
mod settings;
mod smoke;
mod tray;

// Wayland matches the application ID to the desktop filename without its suffix.
const APP_ID: &str = "com.whatsapp";
const ICON: &str = "com.whatsapp.desktop";

struct Ui {
    prefs: glib::KeyFile,
    tray: RefCell<Option<tray::Tray>>,
    header: adw::HeaderBar,
    delete: RefCell<Option<(String, bool)>>,
    detached: RefCell<BTreeMap<usize, detached::View>>,
    detach_next: Cell<bool>,
    next_id: Cell<usize>,
    window: adw::Window,
    picture: gtk::Picture,
    label: gtk::Label,
    progress: gtk::ProgressBar,
    badge: gtk::Label,
    loaded: RefCell<std::collections::BTreeSet<usize>>,
    drops: RefCell<BTreeMap<usize, bool>>,
    zoom: RefCell<BTreeMap<usize, f64>>,
    counts: RefCell<BTreeMap<usize, u32>>,
    list: gtk::Box,
    picker: gtk::MenuButton,
    root: PathBuf,
    active: Cell<usize>,
    views: RefCell<BTreeMap<usize, (String, Browser)>>,
    size: Cell<(i32, i32)>,
    scale: Cell<f32>,
    pending: Cell<bool>,
    closing: Cell<bool>,
    loop_: glib::MainLoop,
}
impl Ui {
    fn update_badge(&self) {
        let count = self
            .counts
            .borrow()
            .get(&self.active.get())
            .copied()
            .unwrap_or_default();
        self.badge
            .set_visible(count > 0 && self.enabled("title_badge"));
        self.badge.set_label(&format!("({count})"));
    }
}
thread_local! {static UI:std::cell::OnceCell<Ui>=const{std::cell::OnceCell::new()};}
fn ui<T>(f: impl FnOnce(&Ui) -> T) -> T {
    UI.with(|slot| f(slot.get().unwrap()))
}
fn browser() -> Option<Browser> {
    UI.try_with(|slot| {
        let u = slot.get()?;
        let view = u.views.borrow().get(&u.active.get()).map(|v| v.1.clone());
        view
    })
    .ok()
    .flatten()
}
fn host() -> Option<BrowserHost> {
    browser()?.host()
}

// Linux CEF paints at 1x. Request physical pixels and compensate with
// Chromium page zoom (each level multiplies the CSS pixel size by 1.2).
fn density(id: Option<usize>) -> f64 {
    ui(|u| id.and_then(|i| u.detached.borrow().get(&i).map(|v| v.scale.get()))
        .unwrap_or_else(|| u.scale.get()) as f64)
}

fn apply_zoom(h: &BrowserHost, id: usize) {
    let offset = ui(|u| u.zoom.borrow().get(&id).copied().unwrap_or_default());
    h.set_zoom_level(density(Some(id)).log(1.2) + offset);
}

fn resize_view(
    picture: &gtk::Picture,
    size: &Cell<(i32, i32)>,
    scale: &Cell<f32>,
    id: usize,
    target: impl FnOnce() -> Option<BrowserHost>,
) {
    let dimensions = (picture.width(), picture.height());
    if dimensions.0 <= 0 || dimensions.1 <= 0 { return }
    // GTK 4.12 added fractional surface scale. Keep GTK 4.10 support.
    let density = picture.native().and_then(|n| n.surface())
        .filter(|s| s.has_property("scale"))
        .map_or_else(|| picture.scale_factor() as f32, |s| s.property::<f64>("scale") as f32);
    let changed = scale.replace(density) != density;
    if size.replace(dimensions) != dimensions || changed {
        if let Some(h) = target() {
            if changed { apply_zoom(&h, id); }
            h.was_resized();
        }
    }
}

wrap_render_handler! {
    struct Renderer {id:usize}
    impl RenderHandler {
        fn view_rect(&self,_b:Option<&mut Browser>,rect:Option<&mut Rect>){
            if let Some(rect)=rect {
                let (width,height)=ui(|u|u.detached.borrow().get(&self.id).map_or_else(||u.size.get(),|v|v.size.get()));
                let scale = density(Some(self.id));
                *rect = Rect {
                    x: 0, y: 0,
                    width: (width as f64 * scale).round() as i32,
                    height: (height as f64 * scale).round() as i32,
                };
            }
        }
        fn update_drag_cursor(&self, _browser: Option<&mut Browser>, operation: DragOperationsMask) {
            ui(|u| {
                if let Some(accepted) = u.drops.borrow_mut().get_mut(&self.id) {
                    *accepted = operation.as_ref().0 & sys::cef_drag_operations_mask_t::DRAG_OPERATION_COPY.0 != 0;
                }
            });
        }
        fn on_paint(&self,_b:Option<&mut Browser>,kind:PaintElementType,_dirty:Option<&[Rect]>,buffer:*const u8,width:i32,height:i32){
            if buffer.is_null()||width<=0||height<=0||kind!=PaintElementType::VIEW{return}
            ui(|u|{
                if u.closing.get(){return}
                let picture=u.detached.borrow().get(&self.id).map(|v|v.picture.clone()).or_else(||(u.active.get()==self.id).then(||u.picture.clone()));
                let Some(picture)=picture.filter(|p|p.is_mapped()) else{return};
                let stride=width as usize*4;
                // CEF's BGRA frame is valid only for the duration of on_paint.
                let pixels=unsafe{std::slice::from_raw_parts(buffer,stride*height as usize)};
                let texture=gdk::MemoryTexture::new(width,height,gdk::MemoryFormat::B8g8r8a8Premultiplied,&glib::Bytes::from(pixels),stride);
                picture.set_paintable(Some(&texture));
            })
        }
    }
}
wrap_life_span_handler! {
    struct Life {id:usize,name:String}
    impl LifeSpanHandler{
        fn on_after_created(&self,b:Option<&mut Browser>){
            if let Some(b)=b{ui(|u|{
                u.pending.set(false);
                u.views.borrow_mut().insert(self.id,(self.name.clone(),b.clone()));
                if u.closing.get(){if let Some(h)=b.host(){h.close_browser(1)}}else if u.detach_next.replace(false){detached::show(&self.name)}else{open(&self.name)}
            })}
        }
        fn on_before_popup(&self,_b:Option<&mut Browser>,_frame:Option<&mut Frame>,_popup:i32,url:Option<&CefString>,_name:Option<&CefString>,_disposition:WindowOpenDisposition,gesture:i32,_features:Option<&PopupFeatures>,_info:Option<&mut WindowInfo>,_client:Option<&mut Option<Client>>,_settings:Option<&mut BrowserSettings>,_extra:Option<&mut Option<DictionaryValue>>,_access:Option<&mut i32>)->i32{
            if let Some(url)=url{handlers::external(&url.to_string(),gesture)}
            1
        }
        fn on_before_close(&self,_b:Option<&mut Browser>){
            ui(|u|{
                u.zoom.borrow_mut().remove(&self.id);
                u.views.borrow_mut().remove(&self.id);if !u.closing.get(){glib::idle_add_local_once(settings::refresh);}u.counts.borrow_mut().remove(&self.id);u.loaded.borrow_mut().remove(&self.id);
                if !u.pending.get() && u.views.borrow().is_empty(){u.loop_.quit()}
            });
        }
    }
}
wrap_client! {
    struct WebClient {id:usize,name:String}
    impl Client {
        fn context_menu_handler(&self)->Option<ContextMenuHandler>{Some(input::ContextMenu::new(self.id))}
        fn download_handler(&self)->Option<DownloadHandler>{Some(handlers::Downloads::new())}
        fn load_handler(&self)->Option<LoadHandler>{Some(handlers::PageStatus::new(self.id))}
        fn request_handler(&self)->Option<RequestHandler>{Some(handlers::Navigation::new())}
        fn permission_handler(&self)->Option<PermissionHandler>{Some(handlers::Media::new(self.id))}
        fn display_handler(&self)->Option<DisplayHandler>{Some(handlers::Titles::new(self.id))}
        fn render_handler(&self)->Option<RenderHandler>{Some(Renderer::new(self.id))}
        fn life_span_handler(&self)->Option<LifeSpanHandler>{Some(Life::new(self.id,self.name.clone()))}
    }
}

fn open(name: &str) {
    if ui(|u| u.pending.get() || u.closing.get()) {
        return;
    }
    ui(|u| {
        u.picker.popdown();
        if detached::is_detached(name) {
            detached::show(name);
            return;
        }
        let existing = u
            .views
            .borrow()
            .iter()
            .find(|(_, v)| v.0 == name)
            .map(|(id, _)| *id);
        let id = existing.unwrap_or_else(|| {
            let next = u.next_id.get();
            u.next_id.set(next + 1);
            next
        });
        if u.active.get() == id {
            return;
        }
        if existing.is_none() {
            let path = u.root.join(format!("WA-{name}"));
            let mut ctx = request_context_create_context(
                Some(&RequestContextSettings {
                    cache_path: CefString::from(path.to_str().unwrap()),
                    persist_session_cookies: 1,
                    ..Default::default()
                }),
                None,
            )
            .expect("CEF profile");
            let mut client = WebClient::new(id, name.to_owned());
            u.pending.set(true);
            let started = browser_host_create_browser(
                Some(&WindowInfo {
                    windowless_rendering_enabled: 1,
                    ..Default::default()
                }),
                Some(&mut client),
                Some(&CefString::from("https://web.whatsapp.com/")),
                Some(&BrowserSettings {
                    windowless_frame_rate: 30,
                    ..Default::default()
                }),
                None,
                Some(&mut ctx),
            );
            if started == 0 {
                u.pending.set(false);
                u.detach_next.set(false);
                eprintln!("Could not start CEF view");
            }
            return;
        }
        if let Some(h) = host() {
            h.set_focus(0);
            h.was_hidden(1);
            if u.enabled("economy") {
                h.close_browser(1)
            }
        }
        u.picture.set_paintable(gdk::Paintable::NONE);
        u.progress.set_visible(false);
        u.active.set(id);
        u.update_badge();
        u.label.set_label(&u.display(name));
        u.prefs.set_string("window", "last", name);
        u.save();
        if let Some(h) = host() {
            h.was_hidden(i32::from(!u.picture.is_mapped()));
            apply_zoom(&h, id);
            h.was_resized();
            h.invalidate(PaintElementType::VIEW);
            h.set_focus(1)
        }
        u.picture.grab_focus();
    })
}

fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.trim() == s
        && s.len() <= 128
        && s.chars().all(|c| c.is_alphanumeric() || " -_".contains(c))
}
fn add_account() {
    let dialog = adw::Window::builder()
        .title("Add account")
        .modal(true)
        .transient_for(&ui(|u| u.window.clone()))
        .default_width(360)
        .resizable(false)
        .build();
    let header = adw::HeaderBar::new();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    let form = gtk::Box::new(gtk::Orientation::Vertical, 12);
    form.set_margin_top(20);
    form.set_margin_bottom(20);
    form.set_margin_start(20);
    form.set_margin_end(20);
    let entry = gtk::Entry::builder()
        .placeholder_text("Account name")
        .max_length(60)
        .activates_default(true)
        .build();
    form.append(&entry);
    let error = gtk::Label::new(None);
    error.add_css_class("error");
    error.set_visible(false);
    form.append(&error);
    let add = gtk::Button::with_label("Add account");
    add.add_css_class("suggested-action");
    form.append(&add);
    toolbar.set_content(Some(&form));
    dialog.set_content(Some(&toolbar));
    dialog.set_default_widget(Some(&add));
    let window = dialog.downgrade();
    add.connect_clicked(move |_| {
        let name = entry.text().trim().to_owned();
        if !valid_name(&name) || ui(|u| u.names().iter().any(|n| u.display(n) == name)) {
            error.set_label("Use letters, numbers, spaces, - or _.");
            error.set_visible(true);
            return;
        }
        if let Err(err) = std::fs::create_dir(ui(|u| u.root.join(format!("WA-{name}")))) {
            error.set_label(if err.kind() == std::io::ErrorKind::AlreadyExists {
                "This account already exists."
            } else {
                "Could not create the account folder."
            });
            error.set_visible(true);
            return;
        }
        if let Some(d) = window.upgrade() {
            d.close()
        }
        settings::refresh();
        open(&name);
    });
    dialog.present();
}
fn add_row(name: &str) {
    let current = ui(|u| u.current().as_deref() == Some(name));
    let count = ui(|u| u.unread(name));
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let label = gtk::Label::new(Some(&ui(|u| {
        let text = u.display(name);
        if count > 0 {
            format!("{text} ({count})")
        } else {
            text
        }
    })));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    row.append(&label);
    let check = gtk::Image::from_icon_name("object-select-symbolic");
    check.set_pixel_size(16);
    check.set_opacity(if current { 1.0 } else { 0.0 });
    row.append(&check);
    let button = gtk::Button::new();
    button.set_child(Some(&row));
    button.add_css_class("flat");
    button.set_hexpand(true);
    let account = name.to_owned();
    button.connect_clicked(move |_| open(&account));
    ui(|u| u.list.append(&button));
}
fn popup(btn: &gtk::MenuButton) -> gtk::Box {
    let pop = gtk::Popover::new();
    let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
    list.set_width_request(200);
    pop.set_child(Some(&list));
    btn.set_popover(Some(&pop));
    list
}
fn build(root: PathBuf, app: &adw::Application) {
    let css = gtk::CssProvider::new();
    css.load_from_data("frame.account-plus { border-radius: 5px; }");
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(), &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let window = adw::Window::builder()
        .application(app)
        .title("WhatsApp")
        .default_width(1240)
        .default_height(820)
        .build();
    window.set_icon_name(Some(ICON));
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&gtk::Label::new(None)));
    let picker = gtk::MenuButton::builder()
        .tooltip_text("Switch account")
        .build();
    picker.add_css_class("flat");
    let title = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let icon = gtk::Image::from_icon_name(ICON);
    icon.set_pixel_size(22);
    let label = gtk::Label::new(Some("WhatsApp"));
    label.add_css_class("title-4");
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label.set_max_width_chars(28);
    let badge = gtk::Label::new(None);
    badge.add_css_class("success");
    badge.set_visible(false);
    title.append(&icon);
    title.append(&label);
    title.append(&badge);
    title.append(&gtk::Image::from_icon_name("pan-down-symbolic"));
    picker.set_child(Some(&title));
    header.pack_start(&picker);
    let list = popup(&picker);
    picker.connect_notify_local(Some("active"), |_, _| {
        glib::idle_add_local_once(settings::refresh);
    });
    let menu = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .tooltip_text("Menu")
        .build();
    menu.add_css_class("flat");
    header.pack_end(&menu);
    menu::bind(&window, &menu);
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Fill)
        .can_shrink(true)
        .focusable(true)
        .hexpand(true)
        .vexpand(true)
        .build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&picture));
    let progress = gtk::ProgressBar::builder()
        .valign(gtk::Align::Start)
        .visible(false)
        .build();
    overlay.add_overlay(&progress);
    toolbar.set_content(Some(&overlay));
    window.set_content(Some(&toolbar));
    input::bind(&picture, None);
    tray::visibility(&picture);
    window.connect_close_request(|w| {
        if tray::can_hide() {
            w.set_visible(false)
        } else {
            menu::quit()
        }
        glib::Propagation::Stop
    });
    let prefs = glib::KeyFile::new();
    let _ = prefs.load_from_file(root.join("settings.ini"), glib::KeyFileFlags::NONE);
    let width = prefs
        .integer("window", "width")
        .unwrap_or(1240)
        .clamp(420, 4096);
    let height = prefs
        .integer("window", "height")
        .unwrap_or(820)
        .clamp(360, 4096);
    window.set_default_size(width, height);
    if prefs.boolean("window", "maximized").unwrap_or(false) {
        window.maximize()
    }
    UI.with(|s| {
        s.set(Ui {
            drops: RefCell::new(BTreeMap::new()),
            zoom: RefCell::new(BTreeMap::new()),
            prefs,
            header,
            tray: Default::default(),
            delete: Default::default(),
            detached: Default::default(),
            detach_next: Cell::new(false),
            next_id: Cell::new(1),
            progress,
            badge,
            loaded: Default::default(),
            counts: Default::default(),
            window,
            picture,
            label,
            list,
            picker,
            root,
            active: Cell::new(0),
            views: Default::default(),
            scale: Cell::new(1.0),
            size: Cell::new((1240, 774)),
            pending: Cell::new(false),
            closing: Cell::new(false),
            loop_: glib::MainLoop::new(None, false),
        })
        .ok()
        .unwrap()
    });
    ui(|u| {
        let accounts = u.root.join("WA-default");
        std::fs::create_dir_all(accounts).unwrap();
        settings::refresh();
        if u.enabled("borderless") {
            menu::run("Borderless mode (hide header & border)")
        }
        if !std::env::args().any(|a| a == "--start-in-tray") || !tray::can_hide() {
            u.window.present()
        }
    });
}

fn main() {
    let args = cef::args::Args::new();
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    let code = execute_process(Some(args.as_main_args()), None, std::ptr::null_mut());
    if code >= 0 {
        std::process::exit(code)
    }
    let opts: Vec<_> = std::env::args().skip(1).collect();
    use std::os::unix::fs::DirBuilderExt;
    let root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap()).join(".local/share"))
        .join("whatsapp-cef");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(&root)
        .unwrap();
    let mut initial = String::from("default");
    if opts.first().is_some_and(|s| s == "--list-accounts") {
        println!("default");
        for item in std::fs::read_dir(&root).unwrap().flatten() {
            let file = item.file_name();
            let Some(name) = file.to_str().and_then(|n| n.strip_prefix("WA-")) else {
                continue;
            };
            if item.file_type().is_ok_and(|t| t.is_dir()) && name != "default" {
                println!("{name}")
            }
        }
        return;
    }
    if opts.first().is_some_and(|s| s == "--account") {
        let Some(name) = opts.get(1).filter(|s| valid_name(s)) else {
            eprintln!("Invalid account name");
            std::process::exit(2)
        };
        initial = name.clone();
        let path = root.join(format!("WA-{name}"));
        if path.is_symlink() {
            std::process::exit(2)
        }
        std::fs::create_dir_all(path).unwrap();
    }
    let settings = Settings {
        javascript_flags: CefString::from("--optimize-for-size"),
        windowless_rendering_enabled: 1,
        root_cache_path: CefString::from(root.to_str().unwrap()),
        ..Default::default()
    };
    if initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut handlers::Desktop::new()),
        std::ptr::null_mut(),
    ) == 0
    {
        return;
    }
    glib::set_prgname(Some(APP_ID));
    glib::set_application_name("WhatsApp");
    if std::env::var_os("GSK_RENDERER").is_none() {
        std::env::set_var("GSK_RENDERER", "cairo");
    }
    adw::init().unwrap();
    gtk::Window::set_default_icon_name(ICON);
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gtk::gio::Cancellable::NONE)
        .expect("Register WhatsApp");
    build(root.clone(), &app);
    let timer = glib::timeout_add_local(Duration::from_millis(10), || {
        do_message_loop_work();
        detached::resize();
        ui(|u| resize_view(&u.picture, &u.size, &u.scale, u.active.get(), host));
        glib::ControlFlow::Continue
    });
    glib::idle_add_local_once(move || {
        if !opts.iter().any(|a| a == "--account") {
            if let Some(last) = ui(|u| {
                u.prefs
                    .string("window", "last")
                    .ok()
                    .filter(|s| u.names().iter().any(|n| n == s.as_str()))
            }) {
                initial = last.to_string()
            }
        }
        ui(|u| resize_view(&u.picture, &u.size, &u.scale, u.active.get(), host));
        open(&initial);
        if opts.first().is_some_and(|s| s == "--manage-accounts") {
            settings::dialog(false)
        }
    });
    if std::env::var_os("WA_NATIVE_SMOKE").is_some() && root.starts_with("/tmp") {
        smoke::verify()
    }
    ui(|u| u.loop_.run());
    timer.remove();
    ui(|u| u.window.destroy());
    shutdown();
    settings::cleanup();
}

#[cfg(test)]
mod tests {
    use super::valid_name;
    #[test]
    fn names_are_single_path_components() {
        for name in ["Personal", "Kantor 2", "Tim_1", "Keluarga-2", "東京"] {
            assert!(valid_name(name));
        }
        for name in [
            "",
            "..",
            "../Work",
            "/etc",
            "Work/Other",
            "  ",
            "Trailing ",
            "bad\nname",
        ] {
            assert!(!valid_name(name));
        }
    }
}
