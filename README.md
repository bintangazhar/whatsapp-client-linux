# WhatsApp Linux

Unofficial Rust desktop client for WhatsApp Web. The native GTK4 and libadwaita
window embeds Chromium via CEF. This project is independent of Meta.

Built with Codex & Claude Code. Both AI coding assistants helped develop this Linux client.

[Download for Linux](https://github.com/bintangazhar/whatsapp-client-linux/releases/latest) · RPM, DEB, Arch Linux, AppImage and tar archive for x86_64

## Verify and install

The release page includes a signed checksum list, an embedded RPM signature
and a detached Arch Linux signature. Before importing the public key, check
its fingerprint against `65F2 EAE8 DCBB F6C7 5CE8 2B49 42D1 BE1A 8B3D 425B`.

On Arch Linux, follow the verification steps on the release page, then run
`sudo pacman -U ./whatsapp-client-linux-bin-*.pkg.tar.zst` in a directory
containing only the intended package and its signature. The
[Arch binary package recipe](packaging/arch-bin/PKGBUILD) uses the published
archive with embedded Chromium.

## Get started

1. Open WhatsApp Linux. On your phone, choose **Linked devices → Link a device** and scan the QR code.
2. Press **Ctrl+.** to open **Manage accounts**. Choose **Add account** to link another profile.
3. Switch profiles from the top-left menu, or use the window icon beside an account to open it separately.

<p align="center">
  <img src="docs/screenshots/accounts.png" width="405" alt="WhatsApp accounts window showing tray settings, unread badges, WhatsApp and Work profiles, and the Add account button">
</p>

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

### Tray, accounts and memory

Open **☰ → Manage accounts** (`Ctrl+.`) to rename accounts, detach a chat
window, set up login autostart or configure the tray. On GNOME, enable the
AppIndicator extension. Closing the main window hides it only if the tray is
available and close-to-tray is enabled. Use **Quit WhatsApp** (`Ctrl+Q`) to exit.
The tray menu includes account selection, unread counts and minimize/restore.

By default, switching accounts keeps the previous session running in the
background. **Release inactive accounts** closes the previous embedded browser
when switching to another account. This can interrupt a call and stops
notifications for that account until you reopen it. Its login stays on disk.
Detached windows stay active. Hiding the main window releases its displayed
frame and suspends painting without closing the active browser.

Use **Privacy permissions** to control microphone, camera, notification
and location requests. Clearing a profile asks for confirmation and quits
the app before removing the selected profile's local data.
Renaming changes the display name and keeps the original directory name
for command-line use.

| Shortcut | Action |
| --- | --- |
| Alt + Left / Right | Back / Forward |
| Ctrl + R / Ctrl + Shift + R | Reload / bypass cache |
| Ctrl + Home | Return to WhatsApp Web |
| Ctrl + Plus / Minus / 0 | Zoom in / out / reset |
| F11 | Toggle full screen |
| Ctrl + Shift + B | Hide or restore the header |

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

## Upgrading from the previous client

Existing browser profiles are preserved. Link your account again by QR code
when switching to the native desktop client.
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
The scripts above package the launcher and require a system browser. The
[release downloads](https://github.com/bintangazhar/whatsapp-client-linux/releases/latest) include the native client and Chromium.
The integration test uses simulated
browser commands and does not access your WhatsApp account.

[MIT license](LICENSE)
