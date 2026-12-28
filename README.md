# WhatsApp Linux · Rust 2.0 alpha

Unofficial Rust desktop client for WhatsApp Web. The native GTK4 and libadwaita
window embeds Chromium via CEF. This project is independent of Meta.

## Run from source

Install Rust, Cargo, pkg-config, GTK 4.10+ and libadwaita 1.4+ development
packages. Fedora users can install `cargo gtk4-devel libadwaita-devel`.
Cargo downloads the matching CEF distribution on the first native build.

```sh
./whatsapp
./whatsapp --account "Work"
./whatsapp --list-accounts
./whatsapp --manage-accounts
```

The development script builds the native app from `native/Cargo.toml`.
Run `./install-local.sh` to replace the per-user launcher and desktop entry
under `~/.local`. Both the desktop shortcut and the `whatsapp` command launch
the same Rust binary. Right-click the shortcut to choose or add an account.

## Window layout

The native header contains an account picker on the left and a menu on the
right. Choose **Add account** to link a second profile. Switching accounts
keeps the same window and hides the inactive Chromium view. Profiles live in
`$XDG_DATA_HOME/whatsapp-cef/WA-NAME` and require a new QR login.

### Optional system browser mode

Use `whatsapp --chrome` to open the previous browser profile in Google Chrome
or Chromium. This fallback uses a private DevTools pipe for the browser header.
Standalone RPM, DEB and AppImage builds still use this mode with Zenity.

## Login and calls

Link each account via QR on first launch. Allow microphone and camera access
for web.whatsapp.com in the browser. Open a conversation and select the voice
or video call icon. Availability depends on the account and browser.
See [WhatsApp Web calling](https://faq.whatsapp.com/2092488194268012/).

The system browser fallback reuses the earlier `--chrome` directory at
`$XDG_DATA_HOME/whatsapp-chrome`. Named profiles live in
`$XDG_DATA_HOME/whatsapp-accounts/NAME`. The data root defaults to
`~/.local/share`. Treat these directories as private. Log out in WhatsApp Web
or unlink the device from your phone. Use the same browser for each profile.

## Upgrading from 1.x

Existing browser profiles are preserved. Sessions from 1.x require a new QR
login. The tray and autostart are unavailable in this alpha.
Disable any previous autostart entry before switching.

## Build and test

```sh
cargo test --locked
cargo test --locked --manifest-path native/Cargo.toml
./packaging/build-rpm.sh
./packaging/build-deb.sh
./packaging/build-appimage.sh
```

Run the appropriate packaging script on the target architecture. RPM requires
rpmbuild, DEB requires dpkg-deb, and AppImage uses appimagetool on x86_64.
AppImage still requires a host browser. The integration test uses simulated
browser commands and does not access your WhatsApp account.

[MIT license](LICENSE)
