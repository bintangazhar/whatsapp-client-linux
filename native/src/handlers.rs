use super::*;

wrap_permission_handler! {
    pub struct Media {id:usize}
    impl PermissionHandler{
        fn on_show_permission_prompt(&self,_browser:Option<&mut Browser>,_id:u64,origin:Option<&CefString>,requested:u32,callback:Option<&mut PermissionPromptCallback>)->i32{
            let Some(cb)=callback else{return 0};
            let trusted=origin.is_some_and(|url|matches!(url.to_string().as_str(),"https://web.whatsapp.com"|"https://web.whatsapp.com/"));
            let what=if requested==PermissionRequestTypes::NOTIFICATIONS.get_raw(){"notifications"}else if requested==PermissionRequestTypes::GEOLOCATION.get_raw(){"location"}else{""};
            if !trusted||what.is_empty()||!ui(|u|u.enabled(what)){
                cb.cont(PermissionRequestResult::DENY);return 1
            }
            let cb=cb.clone();
            gtk::AlertDialog::builder().modal(true).message(format!("Allow web.whatsapp.com to use {what}?")).buttons(["Deny","Allow"]).cancel_button(0).default_button(0).build()
            .choose(Some(&ui(|u|u.window.clone())),gtk::gio::Cancellable::NONE,move|r|{
                cb.cont(if matches!(r,Ok(1)){PermissionRequestResult::ACCEPT}else{PermissionRequestResult::DENY});
            });
            1
        }
        fn on_request_media_access_permission(&self,_browser:Option<&mut Browser>,_frame:Option<&mut Frame>,origin:Option<&CefString>,requested:u32,callback:Option<&mut MediaAccessCallback>)->i32{
            let Some(cb)=callback else{return 0};
            let audio=MediaAccessPermissionTypes::DEVICE_AUDIO_CAPTURE.get_raw();
            let video=MediaAccessPermissionTypes::DEVICE_VIDEO_CAPTURE.get_raw();
            let trusted=origin.is_some_and(|url|matches!(url.to_string().as_str(),"https://web.whatsapp.com"|"https://web.whatsapp.com/"));
            if (requested&audio!=0&&!ui(|u|u.enabled("microphone")))||(requested&video!=0&&!ui(|u|u.enabled("camera")))||!trusted||requested==0||requested & !(audio|video)!=0||!ui(|u|u.active.get()==self.id||u.detached.borrow().contains_key(&self.id)){
                cb.cont(0);return 1
            }
            let devices=if requested==audio{"microphone"}else if requested==video{"camera"}else{"camera and microphone"};
            let prompt=gtk::AlertDialog::builder().modal(true).message(format!("Allow web.whatsapp.com to use your {devices}?")).buttons(["Deny","Allow"]).cancel_button(0).default_button(0).build();
            let cb=cb.clone();
            let id=self.id;
            prompt.choose(Some(&ui(|u|u.window.clone())),gtk::gio::Cancellable::NONE,move|r|{
                cb.cont(if matches!(r,Ok(1)) && ui(|u|(u.active.get()==id||u.detached.borrow().contains_key(&id)) && !u.closing.get()){requested}else{0});
            });
            1
        }
    }
}

wrap_display_handler! {
    pub struct Titles {id:usize}
    impl DisplayHandler{
        fn on_loading_progress_change(&self,_b:Option<&mut Browser>,fraction:f64){
            ui(|u|if self.id==u.active.get(){
                u.progress.set_fraction(fraction.clamp(0.,1.));
                u.progress.set_visible(fraction>0.&&fraction<1.);
            })
        }
        fn on_title_change(&self,_browser:Option<&mut Browser>,title:Option<&CefString>){
            let text=title.map(|s|s.to_string()).unwrap_or_default();
            let count=text.strip_prefix('(').and_then(|s|s.split_once(')')).and_then(|(n,_)|n.parse::<u32>().ok()).unwrap_or(0);
            ui(|u|{
                let old=u.counts.borrow_mut().insert(self.id,count); if old!=Some(count){glib::idle_add_local_once(settings::refresh);}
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
                    if let Some(h) = _b.and_then(|b| b.host()) { apply_zoom(&h, self.id); }
                    eprintln!("WhatsApp Web HTTP {status}");
                    if status==200{ui(|u|{u.loaded.borrow_mut().insert(self.id);})}
                }
            }
        }
    }
}

wrap_browser_process_handler! {
    pub struct Relaunch;
    impl BrowserProcessHandler{
        fn on_already_running_app_relaunch(&self,cmd:Option<&mut CommandLine>,_dir:Option<&CefString>)->i32{
            let manage=cmd.is_some_and(|c|c.has_switch(Some(&CefString::from("manage-accounts")))!=0);
            glib::idle_add_once(move||{
                tray::present();
                if manage{settings::dialog(false)}
            });
            1
        }
    }
}
wrap_app! {
    pub struct Desktop;
    impl App{
        fn browser_process_handler(&self)->Option<BrowserProcessHandler>{Some(Relaunch::new())}
    }
}

wrap_download_handler! {
    pub struct Downloads;
    impl DownloadHandler{
        fn can_download(&self,_b:Option<&mut Browser>,_url:Option<&CefString>,_method:Option<&CefString>)->i32{1}
        fn on_before_download(&self,_b:Option<&mut Browser>,_item:Option<&mut DownloadItem>,suggested:Option<&CefString>,cb:Option<&mut BeforeDownloadCallback>)->i32{
            let Some(cb)=cb.cloned() else{return 0};
            let name=suggested.map(|s|s.to_string()).unwrap_or_default();
            let filename=std::path::Path::new(&name).file_name().and_then(|s|s.to_str()).unwrap_or("WhatsApp file");
            let dialog=gtk::FileDialog::builder().title("Save WhatsApp file").initial_name(filename).build();
            if let Some(downloads)=glib::user_special_dir(glib::UserDirectory::Downloads){
                dialog.set_initial_folder(Some(&gtk::gio::File::for_path(downloads)));
            }
            dialog.save(Some(&ui(|u|u.window.clone())),gtk::gio::Cancellable::NONE,move|result|{
                if let Some(path)=result.ok().and_then(|file|file.path()){
                    if let Some(s)=path.to_str(){cb.cont(Some(&CefString::from(s)),0)}
                }
            });
            1
        }
    }
}
