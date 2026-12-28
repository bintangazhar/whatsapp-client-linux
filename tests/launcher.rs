use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn isolated_browser_launches() {
    let dir = std::env::temp_dir().join(format!("whatsapp-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_whatsapp"))
            .env("PATH", &dir)
            .env("XDG_DATA_HOME", &dir)
            .args(args)
            .output()
            .unwrap()
    };
    let fake = |name: &str, script: &str| {
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    };
    assert!(!run(&[]).status.success());
    fake("chromium", r#"printf '%s\n' "$@""#);
    let default = run(&[]);
    assert!(default.status.success());
    assert_eq!(default.stdout, run(&["--chrome"]).stdout);
    assert!(String::from_utf8(default.stdout)
        .unwrap()
        .contains("whatsapp-chrome\n"));
    fake("google-chrome", r#"echo Chrome; printf '%s\n' "$@""#);
    let work = run(&["--account", "Work 1"]);
    assert_eq!(String::from_utf8(work.stdout.clone()).unwrap(),format!("Chrome\n--user-data-dir={}/whatsapp-accounts/Work 1\n--no-first-run\n--no-default-browser-check\n--app=https://web.whatsapp.com\n--remote-debugging-pipe\n",dir.display()));
    fake("zenity", "echo 'Work 1'");
    assert_eq!(run(&["--manage-accounts"]).stdout, work.stdout);
    assert_eq!(run(&["--list-accounts"]).stdout, b"default\nWork 1\n");
    for name in ["..", "/tmp", "../escape", "", "--help"] {
        assert!(!run(&["--account", name]).status.success());
    }
    assert!(!run(&["--clear-data"]).status.success());
    fs::remove_dir_all(dir).unwrap();
}
