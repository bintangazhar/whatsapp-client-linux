mod chrome;
use std::{
    env, fs, io,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const HELP: &str = "WhatsApp Linux (Rust)
  whatsapp                     Open WhatsApp in the installed desktop window
  whatsapp --account NAME      Open or create a separate profile
  whatsapp --list-accounts     List profile names
  whatsapp --manage-accounts   Choose or add an account
  whatsapp --chrome            Launch using system Chrome or Chromium
  whatsapp --no-tray           Disable the native tray for this launch
  whatsapp --start-in-tray     Start hidden if a native tray is available
  whatsapp --version           Show version";

fn data_home() -> Result<PathBuf, String> {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".local/share"))
        })
        .ok_or_else(|| "Set HOME or XDG_DATA_HOME to an absolute path".into())
}

fn valid(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && name.trim() == name
        && !name.starts_with(['.', '-'])
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " _-.".contains(c))
}

fn profile(root: &Path, name: &str) -> Result<PathBuf, String> {
    if !valid(name) {
        return Err("Invalid account name. Use letters, digits, spaces, underscores, dots or hyphens (max 100 bytes).".into());
    }
    Ok(if name == "default" {
        root.join("whatsapp-chrome")
    } else {
        root.join("whatsapp-accounts").join(name)
    })
}

fn accounts(root: &Path) -> io::Result<Vec<String>> {
    let mut names = vec!["default".to_owned()];
    let entries = match fs::read_dir(root.join("whatsapp-accounts")) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(names),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            if let Ok(name) = entry.file_name().into_string() {
                if valid(&name) && name != "default" {
                    names.push(name)
                }
            }
        }
    }
    names[1..].sort();
    Ok(names)
}

fn launch(path: &Path, name: &str) -> Result<(), String> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .map_err(|e| e.to_string())?;
    if path.is_symlink() {
        return Err("Refusing a symlinked browser profile".into());
    }
    let mut arg = std::ffi::OsString::from("--user-data-dir=");
    arg.push(path);
    for browser in [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
    ] {
        let mut cmd = Command::new(browser);
        cmd.arg(&arg)
            .args([
                "--no-first-run",
                "--no-default-browser-check",
                "--app=https://web.whatsapp.com",
            ])
            .arg("--remote-debugging-pipe");
        let err = match chrome::run(cmd, name) {
            Ok(()) => return Ok(()),
            Err(err) => err,
        };
        if err.kind() != io::ErrorKind::NotFound {
            return Err(format!("{browser}: {err}"));
        }
    }
    Err("Install Google Chrome or Chromium and ensure it is on PATH".into())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    if matches!(
        args.as_slice(),
        [] | ["--no-tray"]
            | ["--start-in-tray"]
            | ["--manage-accounts"]
            | ["--account", _]
            | ["--list-accounts"]
    ) {
        use std::os::unix::process::CommandExt;
        let exe = env::current_exe().map_err(|e| e.to_string())?;
        if let Some(prefix) = exe.parent().and_then(Path::parent) {
            let native = prefix.join("lib/whatsapp-native/whatsapp-native");
            if native.is_file() {
                return Err(Command::new(native).args(&args).exec().to_string());
            }
        }
    }
    let name = match args.as_slice() {
        ["--help" | "-h"] => {
            println!("{HELP}");
            return Ok(());
        }
        ["--version" | "-V"] => {
            println!("WhatsApp {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [] | ["--chrome"] => "default".to_owned(),
        ["--account", name] => name.to_string(),
        ["--list-accounts"] | ["--manage-accounts"] => {
            let names = accounts(&data_home()?).map_err(|e| e.to_string())?;
            if args[0] == "--list-accounts" {
                println!("{}", names.join("\n"));
                return Ok(());
            }
            let result = Command::new("zenity")
                .args([
                    "--entry",
                    "--title=WhatsApp",
                    "--text=Choose an account or type a new name",
                    "--entry-text=default",
                ])
                .args(names)
                .output()
                .map_err(|e| format!("Install Zenity or use --account NAME: {e}"))?;
            if result.status.code() == Some(1) && result.stderr.is_empty() {
                return Ok(());
            }
            if !result.status.success() {
                return Err(String::from_utf8_lossy(&result.stderr).into_owned());
            }
            String::from_utf8(result.stdout)
                .map_err(|e| e.to_string())?
                .trim_end()
                .to_owned()
        }
        _ => return Err(HELP.into()),
    };
    launch(&profile(&data_home()?, &name)?, &name)
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("whatsapp: {e}");
            ExitCode::FAILURE
        }
    }
}
