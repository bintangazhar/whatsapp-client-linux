use serde_json::{json, Value};
use std::{
    io::{self, BufRead, BufReader, Write},
    os::fd::AsRawFd,
    os::unix::process::CommandExt,
    process::Command,
};

const WORLD: &str = "WhatsAppLinux";
fn names() -> Vec<String> {
    super::data_home()
        .ok()
        .and_then(|p| super::accounts(&p).ok())
        .unwrap_or_default()
}

fn header(name: &str) -> String {
    let config = json!({"names":names(),"current":name,"icon":include_str!("../data/com.whatsapp.desktop.svg")});
    format!("({})({config})", include_str!("header.js"))
}

// Chrome reads NUL-delimited DevTools messages on fd 3 and writes on fd 4.
// Keeping both ends private avoids exposing a debugging port on localhost.
pub fn run(mut command: Command, name: &str) -> io::Result<()> {
    let (input, mut stream) = io::pipe()?;
    let (reader, output) = io::pipe()?;
    let (fd, out) = (input.as_raw_fd(), output.as_raw_fd());
    // SAFETY: both pipe ends live through spawn. Only async-signal-safe descriptor
    // operations run between fork and exec. Duplicate above both targets first.
    unsafe {
        command.pre_exec(move || {
            let copy = libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 5);
            let write_copy = libc::fcntl(out, libc::F_DUPFD_CLOEXEC, 5);
            if write_copy < 0
                || copy < 0
                || libc::dup2(copy, 3) < 0
                || libc::dup2(write_copy, 4) < 0
            {
                return Err(io::Error::last_os_error());
            }
            libc::close(copy);
            libc::close(write_copy);
            Ok(())
        });
    }
    let mut child = command.spawn()?;
    drop((input, output));
    let result = serve(reader, &mut stream, name);
    drop(stream);
    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other(format!("Browser exited with {status}")));
    }
    match result {
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
            ) =>
        {
            Ok(())
        }
        r => r,
    }
}

fn serve(reader: io::PipeReader, stream: &mut io::PipeWriter, name: &str) -> io::Result<()> {
    let mut reader = BufReader::new(reader);
    let mut id = 0;
    let mut send = |session: &str, method: &str, params: Value| -> io::Result<()> {
        id += 1;
        let mut msg = json!({"id":id,"method":method,"params":params});
        if !session.is_empty() {
            msg["sessionId"] = json!(session)
        }
        serde_json::to_writer(&mut *stream, &msg)?;
        stream.write_all(&[0])
    };
    send(
        "",
        "Target.setDiscoverTargets",
        json!({"discover":true,"filter":[{"type":"page"}]}),
    )?;
    let mut sessions = std::collections::HashMap::<String, String>::new();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        if reader.read_until(0, &mut buf)? == 0 {
            return Ok(());
        }
        buf.pop();
        let event: Value = serde_json::from_slice(&buf)?;
        let p = &event["params"];
        let session = event["sessionId"].as_str().unwrap_or_default();
        match event["method"].as_str().unwrap_or_default() {
            "Target.targetCreated" | "Target.targetInfoChanged" => {
                let info = &p["targetInfo"];
                if info["url"]
                    .as_str()
                    .unwrap_or_default()
                    .starts_with("https://web.whatsapp.com/")
                {
                    let target = info["targetId"].as_str().unwrap_or_default().to_owned();
                    if sessions.contains_key(&target) {
                        continue;
                    }
                    sessions.insert(target.clone(), String::new());
                    send(
                        "",
                        "Target.attachToTarget",
                        json!({"targetId":target,"flatten":true}),
                    )?;
                }
            }
            "Target.attachedToTarget" => {
                let Some(slot) =
                    sessions.get_mut(p["targetInfo"]["targetId"].as_str().unwrap_or_default())
                else {
                    continue;
                };
                let session = p["sessionId"].as_str().unwrap_or_default();
                *slot = session.to_owned();
                send(session, "Page.enable", json!({}))?;
                send(session, "Runtime.enable", json!({}))?;
                send(
                    session,
                    "Runtime.addBinding",
                    json!({"name":"waLinuxAction","executionContextName":WORLD}),
                )?;
                send(
                    session,
                    "Page.addScriptToEvaluateOnNewDocument",
                    json!({"worldName":WORLD,"source":header(name),"runImmediately":true}),
                )?;
            }
            "Runtime.bindingCalled"
                if !session.is_empty()
                    && sessions.values().any(|s| s == session)
                    && p["name"] == "waLinuxAction" =>
            {
                let action = p["payload"].as_str().unwrap_or_default();
                if action == "ready" {
                    eprintln!("WhatsApp header ready");
                    continue;
                }
                if action == "refresh" {
                    send(
                        session,
                        "Runtime.evaluate",
                        json!({"contextId":p["executionContextId"],"expression":format!("window.waLinuxAccounts({})",json!(names()))}),
                    )?;
                    continue;
                }
                let mut cmd = Command::new(std::env::current_exe()?);
                if action == "manage" {
                    cmd.arg("--manage-accounts");
                } else if let Some(account) = action
                    .strip_prefix("open:")
                    .filter(|a| names().iter().any(|n| n == a))
                {
                    cmd.args(["--account", account]);
                } else {
                    continue;
                }
                std::thread::spawn(move || {
                    let _ = cmd.status();
                });
            }
            "Target.targetDestroyed" => {
                sessions.remove(p["targetId"].as_str().unwrap_or_default());
            }
            _ => {}
        }
    }
}
