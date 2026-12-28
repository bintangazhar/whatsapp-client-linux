use super::*;

wrap_permission_handler! {
    pub struct Media {id:usize}
    impl PermissionHandler{
        fn on_request_media_access_permission(&self,_browser:Option<&mut Browser>,_frame:Option<&mut Frame>,origin:Option<&CefString>,requested:u32,callback:Option<&mut MediaAccessCallback>)->i32{
            let Some(cb)=callback else{return 0};
            let audio=MediaAccessPermissionTypes::DEVICE_AUDIO_CAPTURE.get_raw();
            let video=MediaAccessPermissionTypes::DEVICE_VIDEO_CAPTURE.get_raw();
            let trusted=origin.is_some_and(|url|matches!(url.to_string().as_str(),"https://web.whatsapp.com"|"https://web.whatsapp.com/"));
            if !trusted||requested==0||requested & !(audio|video)!=0||!ui(|u|u.active.get()==self.id){
                cb.cont(0);return 1
            }
            let devices=if requested==audio{"microphone"}else if requested==video{"camera"}else{"camera and microphone"};
            let prompt=gtk::AlertDialog::builder().modal(true).message(format!("Allow web.whatsapp.com to use your {devices}?")).buttons(["Deny","Allow"]).cancel_button(0).default_button(0).build();
            let cb=cb.clone();
            let id=self.id;
            prompt.choose(Some(&ui(|u|u.window.clone())),gtk::gio::Cancellable::NONE,move|r|{
                cb.cont(if matches!(r,Ok(1)) && ui(|u|u.active.get()==id && !u.closing.get()){requested}else{0});
            });
            1
        }
    }
}

wrap_display_handler! {
    pub struct Titles {id:usize}
    impl DisplayHandler{
        fn on_title_change(&self,_browser:Option<&mut Browser>,title:Option<&CefString>){
            let text=title.map(|s|s.to_string()).unwrap_or_default();
            let count=text.strip_prefix('(').and_then(|s|s.split_once(')')).and_then(|(n,_)|n.parse::<u32>().ok()).unwrap_or(0);
            ui(|u|{
                u.counts.borrow_mut().insert(self.id,count);
                if u.active.get()==self.id{u.update_badge()}
            })
        }
    }
}

pub fn external(url: &str, gesture: i32) {
    if gesture != 0 && (url.starts_with("https://") || url.starts_with("http://")) {
        let _ = gtk::gio::AppInfo::launch_default_for_uri(url, gtk::gio::AppLaunchContext::NONE);
    }
}
wrap_request_handler! {
    pub struct Navigation;
    impl RequestHandler{
        fn on_before_browse(&self,_b:Option<&mut Browser>,frame:Option<&mut Frame>,request:Option<&mut Request>,gesture:i32,_redirect:i32)->i32{
            if frame.is_some_and(|f|f.is_main()!=0){
                if let Some(req)=request{
                    let url=CefString::from(&req.url()).to_string();
                    if !url.starts_with("https://web.whatsapp.com/") && url!="about:blank"{
                        external(&url,gesture);
                        return 1;
                    }
                }
            }
            0
        }
    }
}

wrap_load_handler! {
    pub struct PageStatus {id:usize}
    impl LoadHandler {
        fn on_load_end(&self,_b:Option<&mut Browser>,frame:Option<&mut Frame>,status:i32){
            if let Some(frame)=frame{
                if frame.is_main()!=0 && CefString::from(&frame.url()).to_string().starts_with("https://web.whatsapp.com/"){
                    eprintln!("WhatsApp Web HTTP {status}");
                    if status==200{ui(|u|{u.loaded.borrow_mut().insert(self.id);})}
                }
            }
        }
    }
}
