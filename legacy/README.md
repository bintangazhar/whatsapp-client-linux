<div align="center">

<img src="data/com.whatsapp.desktop.svg" alt="WhatsApp logo" width="96" height="96">

# WhatsApp Linux

**Unofficial native WhatsApp client for Linux: GTK 4 + libadwaita + WebKitGTK, no Electron.**

[![Version](https://img.shields.io/badge/version-1.1.0-blue.svg)](https://semver.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Linux-lightgrey.svg)](#requirements)
[![Build](https://github.com/bintangazhar/whatsapp-client-linux/actions/workflows/build.yml/badge.svg)](https://github.com/bintangazhar/whatsapp-client-linux/actions/workflows/build.yml)

WhatsApp Web in a native Linux window: persistent multi-account logins, system tray, dark/light
following your system, and notifications. It is a single Python program reusing the
GTK/WebKit stack your distribution already ships, so the packages stay tiny
instead of bundling a second browser.

> **Unofficial:** This is a community wrapper, not affiliated with or endorsed by
> Meta Platforms, Inc. WhatsApp does not publish an official Linux desktop app or
> AppImage; the only official clients are the mobile apps and WhatsApp Web.

</div>

## Table of Contents

- [Features](#features)
- [Requirements](#requirements)
- [Installation](#installation)
  - [Option A: RPM (Fedora/RHEL family)](#option-a-rpm-fedora-rhel-family)
  - [Option B: DEB (Ubuntu/Debian family)](#option-b-deb-ubuntu-debian-family)
  - [Option C: AppImage (any distro)](#option-c-appimage-any-distro)
    - [Integrate with Gear Lever](#integrate-with-gear-lever)
    - [Integrate with AppManager](#integrate-with-appmanager)
  - [Option D: Flatpak (any distro)](#option-d-flatpak-any-distro)
  - [Option E: Arch Linux and derivatives](#option-e-arch-linux-and-derivatives-arch-cachyos-manjaro-endeavouros)
  - [Option F: Per-user install](#option-f-per-user-install)
  - [Option G: Run from source](#option-g-run-from-source)
  - [Verify your download](#verify-your-download)
- [Usage](#usage)
  - [First login](#first-login)
  - [Multiple accounts](#multiple-accounts)
  - [System tray](#system-tray)
  - [Borderless mode](#borderless-mode)
  - [Keyboard shortcuts](#keyboard-shortcuts)
  - [Command-line options](#command-line-options)
  - [Files and locations](#files-and-locations)
- [Security: is my login safe?](#security-is-my-login-safe)
- [Troubleshooting](#troubleshooting)
- [Development](#development)
  - [Project structure](#project-structure)
  - [Build the packages](#build-the-packages)
  - [Versioning and releasing](#versioning-and-releasing)
- [Contributing](#contributing)
- [License](#license)
- [Trademarks and attributions](#trademarks-and-attributions)

## Features

- **Multiple accounts**: each account has its own separate persistent login
  profile; open several at once in separate windows, add/remove them from any
  window's menu (*Add account…* / *Manage accounts…*).
- **System tray** (StatusNotifier): click to open your accounts; the menu shows
  per-account unread counts. The tray icon is **monochrome and adaptive**: a
  white glyph in dark mode, black in light mode, updated live when the system
  scheme changes. Windows can close to the tray instead of quitting.
- **Borderless mode**: hide the header bar and window border/shadow for a
  full-content view (`Ctrl+Shift+B`); hover the top edge to reveal the header.
- **Native desktop experience**: libadwaita styling, follows the system
  dark/light preference, dock entry with the official WhatsApp glyph icon,
  unread badge in the header bar and window title (`WhatsApp (3)`).
- **Camera**: works in-app, including webcams that only reach their best
  resolution as MJPEG (which WebKitGTK's own capture cannot start). The app
  captures with GStreamer itself and hands frames to WhatsApp Web, so *Take
  photo* and video messages work without leaving the app.
- **Calls** require WebRTC, which some WebKitGTK builds lack. Run
  `./whatsapp --chrome` from source or `whatsapp --chrome` after installation
  to use system Google Chrome or Chromium in a standalone window.
  This mode skips GTK and its tray, account manager and permission settings.
  Link your device once via QR and allow microphone and camera access in the
  browser. Calls depend on [WhatsApp Web availability](https://faq.whatsapp.com/2092488194268012/).
  The separate browser profile persists in `$XDG_DATA_HOME/whatsapp-chrome`
  (default `~/.local/share/whatsapp-chrome`). Log out in that window to
  disconnect it. GTK's `--clear-data` leaves this profile intact.
- **Downloads** go to `~/Downloads` with a confirmation toast; external links
  open in your system browser (`mailto:`/`tel:` handled too).
- **Small packages**: single-file Python/PyGObject program; no Electron, no bundled
  Chromium, no telemetry. The loading progress overlays the web view, so there
  is never a grey gap under the header bar.

## Requirements

| Distribution | Recommended install | Runtime dependencies |
| --- | --- | --- |
| Fedora 45 Workstation | RPM (Option A) | `python3`, `python3-gobject`, `gtk4`, `libadwaita`, `webkitgtk6.0`, `gstreamer1-plugins-good` (preinstalled) |
| Ubuntu 24.10+ / Debian 13+ | DEB (Option B) | `python3-gi`, `gir1.2-gtk-4.0`, `gir1.2-adw-1`, `gir1.2-webkit2-6.0`, `gir1.2-gstreamer-1.0`, `gstreamer1.0-plugins-good` (pulled in automatically by the package) |
| Arch Linux / CachyOS / derivatives | PKGBUILD (Option E) | `python`, `python-gobject`, `gtk4`, `libadwaita`, `webkit2gtk-6.0`, `gst-plugins-good` (pulled in by makepkg) |
| Any other distro | AppImage (Option C) or Flatpak (Option D) | Bundled by the package; host needs a modern glibc and GTK/WebKit helper processes for the AppImage |
| GNOME tray icons | n/a | The [AppIndicator Support](https://extensions.gnome.org/extension/615/appindicator-support/) shell extension on GNOME (Fedora: `sudo dnf install gnome-shell-extension-appindicator`); KDE/Xfce/etc. show the tray natively |

Ubuntu 24.04 LTS and older Debian releases ship WebKitGTK 4.1 (GTK 3) instead of
6.0 (GTK 4): use the AppImage or Flatpak there, which bundle the required stack.

## Installation

All packages are attached to each
[GitHub release](https://github.com/bintangazhar/whatsapp-client-linux/releases).

### Option A: RPM (Fedora/RHEL family)

```bash
sudo dnf install ./whatsapp-1.1.0-1.fc45.noarch.rpm
```

To remove it later: `sudo dnf remove whatsapp`.

### Option B: DEB (Ubuntu/Debian family)

```bash
sudo apt install ./whatsapp_1.1.0_amd64.deb   # Intel/AMD 64-bit
sudo apt install ./whatsapp_1.1.0_arm64.deb   # ARM64: Raspberry Pi, ARM servers, other AArch64 machines
```

To remove it later: `sudo apt remove whatsapp`.

### Option C: AppImage (any distro)

```bash
chmod +x WhatsApp-1.1.0-x86_64.AppImage
./WhatsApp-1.1.0-x86_64.AppImage
```

The AppImage bundles Python/PyGObject/GTK/WebKitGTK libraries (built with the
official `appimagetool`). Known limitation: WebKitGTK locates its helper
processes via a compiled-in absolute path, so very recent WebKitGTK 6 helper
binaries on the host get used when present. Prefer your distro package (RPM/DEB)
when available (see [Security](#security-is-my-login-safe)).

#### Integrate with Gear Lever

Running the AppImage directly works, but installing it through a manager puts
it in your app grid with its icon and lets you update or remove it cleanly.

- **Gear Lever** ([Flathub](https://flathub.org/apps/details/it.mijorus.gearlever) ·
  [GitHub](https://github.com/mijorus/gearlever)): install it with
  `flatpak install flathub it.mijorus.gearlever`, then open Gear Lever and
  drag `WhatsApp-1.1.0-x86_64.AppImage` into its window (or right-click the
  AppImage in your file manager and choose *Open With → Gear Lever*). Gear
  Lever integrates the app into your menu and icon theme, keeps AppImages
  organized in one folder, and can check later releases for updates. CLI
  alternative: `flatpak run it.mijorus.gearlever --help`.

#### Integrate with AppManager

- **AppManager** ([GitHub](https://github.com/kem-a/AppManager)): download the
  latest release from its
  [GitHub releases](https://github.com/kem-a/AppManager/releases), run
  `chmod +x AppManager*.AppImage`, double-click it and drag to install
  AppManager itself. Afterwards, double-click
  `WhatsApp-1.1.0-x86_64.AppImage` and drag it into AppManager's window: it
  moves the app to `~/Applications`, wires up the desktop entry and icon, and
  can keep it updated (including delta updates). Terminal alternative, once
  AppManager is installed: `app-manager install /path/to/WhatsApp-1.1.0-x86_64.AppImage`,
  and later `app-manager update /path/to/WhatsApp-1.1.0-x86_64.AppImage`.

### Option D: Flatpak (any distro)

Build from the manifest in this repository (requires `flatpak-builder`):

```bash
flatpak-builder --user --install build-dir packaging/com.whatsapp.desktop.yml
flatpak run com.whatsapp.desktop
```

The manifest uses the GNOME runtime, which ships Python 3, PyGObject and
WebKitGTK 6: only this app's single-file program is built, from the tagged
source.

### Option E: Arch Linux and derivatives (Arch, CachyOS, Manjaro, EndeavourOS)

Build and install from the PKGBUILD in this repository (requires `base-devel`):

```bash
cd /tmp
git clone https://github.com/bintangazhar/whatsapp-client-linux.git
cd whatsapp-client-linux/packaging
makepkg -si
```

The package is architecture-independent (`arch=('any')`), so the same PKGBUILD works on x86_64 and ARM64 Arch systems. To publish it to the AUR, generate `.SRCINFO` with `makepkg --printsrcinfo > .SRCINFO` on an Arch machine and push both files to your AUR repository.

### Option F: Per-user install

No sudo required; installs to `~/.local`:

```bash
./install-local.sh
whatsapp
```

### Option G: Run from source

```bash
./whatsapp
```

### Verify your download

Every release ships a `SHA256SUMS` file. Verify with:

```bash
sha256sum -c SHA256SUMS
```

## Usage

### First login

1. Launch WhatsApp: WhatsApp Web shows a QR code.
2. On your phone: **WhatsApp → Settings → Linked devices → Link a device**, then
   scan the QR code.
3. Done. Chats and media work as they do in a browser tab (and calls too,
   where the system WebKitGTK supports WebRTC), in a native window that stays
   logged in.

### Multiple accounts

- **Add:** any window's menu → *Add account…*, name it (e.g. `Work`), then scan
  its QR code in the new window.
- **Open/close:** *Manage accounts…* lists every account; **Open** shows its
  window, **Remove** closes it and deletes its stored login from this computer
  (the account and your chats are unaffected: you can link it again anytime).
- **CLI:** `whatsapp --account Work` opens only that account (creating it if
  needed); `whatsapp --manage-accounts` opens the manager on launch.

Account data lives in `~/.local/share/whatsapp/profiles/<account-id>/` and the
account list in `~/.config/whatsapp/accounts.json`.

### System tray

The tray icon appears when a StatusNotifier watcher is available. On GNOME
that means the
[AppIndicator Support](https://extensions.gnome.org/extension/615/appindicator-support/)
shell extension: install it from that page or via your Extension Manager app
(on Fedora: `sudo dnf install gnome-shell-extension-appindicator`), then log
out and back in. KDE/Xfce and other desktops ship a watcher built in.

- **Left-click**: open all account windows.
- **Right-click menu**: your accounts (with unread counts), *Add account…*,
  *Manage accounts…*, *Quit WhatsApp*.
- **Close to tray**: closing a window hides it to the tray instead of quitting,
  so notifications keep arriving. Toggle in *Manage accounts…*
  (*Close window to tray instead of quitting*). Quit for real from the tray menu.
- `whatsapp --no-tray` disables the tray (and close-to-tray) for that run.

### Borderless mode

Toggle from the window menu (*Borderless mode*) or press `Ctrl+Shift+B`. The
header bar and window border/shadow disappear for a full-content view; move the
mouse to the top edge to reveal the header again. The setting is remembered per
account.

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+R` | Reload |
| `Ctrl+Shift+R` | Hard reload (bypass cache) |
| `Ctrl +` / `Ctrl -` / `Ctrl 0` | Zoom in / out / reset |
| `F11` | Full screen |
| `Ctrl+Shift+B` | Borderless mode on/off |

### Command-line options

| Option | Description |
| --- | --- |
| `--account NAME` | Open only this account (by name or id); creates it if it does not exist |
| `--manage-accounts` | Open the account manager on launch |
| `--no-tray` | Disable the system tray icon / close-to-tray for this run |
| `--clear-data` | Delete all stored logins/profiles and exit (account names are kept) |
| `--chrome` | Launch Chrome or Chromium for calls (use alone, requires a browser on PATH) |
| `--version` | Print the version and exit |

Run `whatsapp --help` for the full list.

### Files and locations

| Path | Purpose |
| --- | --- |
| `~/.local/share/whatsapp/profiles/<id>/` | Per-account login data (WebKit storage): **treat like a browser profile** |
| `~/.cache/whatsapp/profiles/<id>/` | Per-account web cache |
| `~/.config/whatsapp/accounts.json` | Account list plus settings (tray preferences) |
| `~/.config/whatsapp/windows/<id>.json` | Per-account window size / borderless state |

## Security: is my login safe?

Short version: **as safe as WhatsApp Web in a browser on this machine.**

- The wrapper is a single readable Python file ([`whatsapp`](whatsapp)) using only
  system GTK/WebKit. It contains **no telemetry, no analytics, no update checker
  and no network code of its own**: the only thing that ever loads is
  `https://web.whatsapp.com` (plus the sub-resources that page itself loads).
  Message end-to-end encryption is untouched: it still happens between your
  devices, performed by WhatsApp's own web code, exactly as in Chrome/Firefox.
- **Your session lives in the profile** (per-account directories above): the
  same model as a browser profile. Anyone who can read those files *as your
  user* while the disk is unlocked could copy the linked-device session.
  Mitigations: keep your account password private, use full-disk encryption
  (LUKS) and screen lock, do not run the app as root, review **Linked
  devices** on your phone occasionally, and log out any device you do not
  recognize: or run `whatsapp --clear-data`.
- **Permissions are gated**: camera/mic, clipboard and notification requests
  are auto-granted *only* when the asking page is a `whatsapp.com` origin;
  every other origin is denied.
- **Prefer your distro package** (RPM/DEB) over the AppImage: it uses the system
  WebKitGTK *with its sandbox enabled* and receives security updates via your
  package manager. The AppImage bundles frozen libraries and must disable
  WebKit's sandbox to run inside its mount: fine for a quick try-out, not the
  best choice for your daily login. The Flatpak build runs in the Flatpak
  sandbox with a maintained GNOME runtime.
- External links open in your system browser; downloads land in `~/Downloads`.
  The WebKit inspector is off unless `WHATSAPP_DEBUG=1` is set.
- Found a vulnerability? See [SECURITY.md](SECURITY.md).

## Troubleshooting

| Problem | Fix |
| --- | --- |
| Stuck on QR / keeps logging out | `whatsapp --clear-data`, relaunch, re-scan |
| Camera not found / black | Check *Manage accounts…* → camera permission is on and no other app holds the webcam; `WHATSAPP_NATIVE_CAMERA=0 whatsapp` falls back to WebKit's own capture for comparison |
| Voice/video call does not start | Run `whatsapp --chrome` and check browser microphone and camera permissions |
| Page looks broken after an update | Menu → *Hard reload (bypass cache)* |
| No tray icon on GNOME | Install the [AppIndicator Support](https://extensions.gnome.org/extension/615/appindicator-support/) extension (Extension Manager, website, or `sudo dnf install gnome-shell-extension-appindicator` on Fedora), log out/in, then restart the app |
| Closed the window and “lost” the app | It closed to the tray: click the tray icon, or relaunch from your app grid |
| DEB install fails on Ubuntu 24.04 | That release ships WebKitGTK 4.1 only: use the AppImage or Flatpak instead |
| Want the dev console | `WHATSAPP_DEBUG=1 whatsapp` (enables the WebKit inspector) |
| Uninstall (RPM) | `sudo dnf remove whatsapp` |
| Uninstall (DEB) | `sudo apt remove whatsapp` |
| Uninstall (local) | Remove `~/.local/bin/whatsapp`, the `.desktop`/icon files under `~/.local/share/`, and `~/.local/share/whatsapp` |

## Development

### Project structure

```
.
├── whatsapp                         # the app (single-file Python 3 / PyGObject program)
├── install-local.sh                 # per-user install to ~/.local
├── data/
│   ├── com.whatsapp.desktop         # desktop entry
│   ├── com.whatsapp.desktop.metainfo.xml  # AppStream metadata (Fedora/Flathub)
│   ├── com.whatsapp.desktop.svg     # app icon (official glyph)
│   ├── com.whatsapp.desktop-symbolic.svg  # monochrome tray icon
│   ├── com.whatsapp.desktop.png     # 256px icon
│   └── brand/                       # original Brand Resource Center glyph (provenance)
├── packaging/
│   ├── whatsapp.spec                # Fedora/RPM spec
│   ├── build-rpm.sh                 # build the .rpm with rpmbuild
│   ├── build-deb.sh                 # build the .deb with dpkg-deb
│   ├── build-appimage.sh            # build the AppImage (bundled libs)
│   └── com.whatsapp.desktop.yml     # Flatpak manifest (GNOME runtime)
├── CHANGELOG.md                     # release history (Keep a Changelog + SemVer)
├── CONTRIBUTING.md
├── SECURITY.md
└── LICENSE                          # MIT
```

### Build the packages

RPM (Fedora/RHEL family):

```bash
sudo dnf install rpm-build python3-gobject gtk4 libadwaita webkitgtk6.0
./packaging/build-rpm.sh
# → ~/rpmbuild/RPMS/noarch/whatsapp-1.1.0-1.fc45.noarch.rpm
```

DEB (Debian/Ubuntu family):

```bash
sudo apt install dpkg-dev
./packaging/build-deb.sh
# → ./whatsapp_1.1.0_amd64.deb and ./whatsapp_1.1.0_arm64.deb (build-deb.sh arm64)
```

AppImage (any distro):

```bash
./packaging/build-appimage.sh   # downloads appimagetool if needed
# → ./WhatsApp-1.1.0-x86_64.AppImage
```

The AppImage bundles the interpreter, PyGObject, typelibs and the
GTK/WebKitGTK shared libraries (collected via `ldd`); the host glibc/loader and
WebKit helper processes are used from the system (see the limitation in
[Option C](#option-c-appimage-any-distro)). Build it on the oldest glibc you
intend to support. Tip: if `/tmp` quota (tmpfs) is tight, build with
`TMPDIR="$PWD/.build-tmp"` so staging happens on disk.

Flatpak (any distro):

```bash
flatpak-builder --user --install build-dir packaging/com.whatsapp.desktop.yml
# → build-dir (run with: flatpak run com.whatsapp.desktop)
```

CI builds all of the above on every push: Fedora for the RPM/AppImage, Ubuntu
for the DEB, and the official Flatpak builder action for the Flatpak bundle.

### Versioning and releasing

This project follows [Semantic Versioning 2.0.0](https://semver.org/):

- **MAJOR**: incompatible changes,
- **MINOR**: backward-compatible functionality,
- **PATCH**: backward-compatible fixes.

Releases are tagged `vX.Y.Z` (e.g. `v1.1.0`) and documented in
[CHANGELOG.md](CHANGELOG.md) following
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). To cut a release:

1. Bump the version in `whatsapp` (`VERSION`), `packaging/whatsapp.spec`,
   `packaging/build-rpm.sh`, `packaging/build-deb.sh` and
   `packaging/build-appimage.sh`.
2. Move the *Unreleased* section in [CHANGELOG.md](CHANGELOG.md) under the new
   version heading with today's date (ISO 8601).
3. Build the RPM, DEB and AppImage; generate `SHA256SUMS`.
4. Tag and publish:
   `git tag -a vX.Y.Z -m "vX.Y.Z"` then
   `gh release create vX.Y.Z WhatsApp-X.Y.Z-x86_64.AppImage whatsapp-X.Y.Z-1.fc45.noarch.rpm whatsapp_X.Y.Z_amd64.deb SHA256SUMS`.

## Contributing

Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) for setup,
code style and pull-request guidelines.

## License

This project is released under the [MIT License](LICENSE).
You may use, copy, modify, merge, publish, distribute, sublicense and sell
copies of the software, subject to including the copyright and permission
notice. The software is provided **as-is, without any warranty**: see the
license for details.

## Trademarks and attributions

WhatsApp, and the WhatsApp glyph logo, are trademarks of Meta Platforms, Inc.
This project is an unofficial community wrapper and is not affiliated with,
endorsed by, or sponsored by Meta. The app icon uses the official glyph from
the WhatsApp Brand Resource Center (`Digital_Glyph_Green_RGB_2026`), unmodified
except for canvas padding; the original files are kept in [`data/brand/`](data/brand/)
for provenance. Fedora, Ubuntu, Debian, GNOME and KDE are trademarks of their
respective owners.
