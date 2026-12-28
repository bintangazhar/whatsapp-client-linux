# WhatsApp Linux · Rust 2.0 alpha

Unofficial Linux launcher for WhatsApp Web. The Rust executable starts Google
Chrome or Chromium in an app window and hands the process over to the browser.
The browser handles WebRTC, downloads, notifications and media permissions.
This project is independent of Meta.

## Run from source

Install Rust and Cargo, plus Google Chrome or Chromium on PATH. Install Zenity
for the graphical account chooser. No external Rust crates are required.

```sh
./whatsapp
./whatsapp --account "Work"
./whatsapp --list-accounts
./whatsapp --manage-accounts
```

The development script runs Cargo. For a standalone optimized launcher run
`cargo build --release --locked` and start `./target/release/whatsapp`.
Run `./install-local.sh` to replace the per-user launcher and desktop entry
under `~/.local`. With the [GTK dependencies](legacy/README.md) installed, the per-user
desktop shortcut and `whatsapp` command open the original GTK window. Use
**☰ → Manage accounts** to add an account. The header switcher appears
when there are multiple accounts. Right-click the shortcut for Chrome calls.
The `whatsapp-chrome` CLI and standalone Rust packages continue to open Chromium.
GTK and Chrome keep separate logins.

## Login and calls

Link each account via QR on first launch. Allow microphone and camera access
for web.whatsapp.com in the browser. Open a conversation and select the voice
or video call icon. Availability depends on the account and browser.
See [WhatsApp Web calling](https://faq.whatsapp.com/2092488194268012/).

The default profile reuses the earlier `--chrome` directory at
`$XDG_DATA_HOME/whatsapp-chrome`. Named profiles live in
`$XDG_DATA_HOME/whatsapp-accounts/NAME`. The data root defaults to
`~/.local/share`. Treat these directories as private. Log out in WhatsApp Web
or unlink the device from your phone. Use the same browser for each profile.

## Migration from GTK

WebKit logins stay intact and require a separate QR login in Chrome.
The Rust alpha does not implement the GTK tray, unread badge, custom shortcuts,
autostart or close-to-tray. Disable any previous GTK autostart entry before
switching. The old app remains available from the checkout via
`./whatsapp --legacy` with its [GTK dependencies](legacy/README.md).
The Flatpak manifest still targets the previous GTK release.

## Build and test

```sh
cargo test --locked
./packaging/build-rpm.sh
./packaging/build-deb.sh
./packaging/build-appimage.sh
```

Run the appropriate packaging script on the target architecture. RPM requires
rpmbuild, DEB requires dpkg-deb, and AppImage uses appimagetool on x86_64.
AppImage still requires a host browser. The integration test uses simulated
browser commands and does not access your WhatsApp account.

[MIT license](LICENSE)
