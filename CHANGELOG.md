# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.0.1] - 2026-12-31

### Fixed

- The native client routes dropped and copied files to the chat composer so WhatsApp opens the attachment preview. It also reads the GNOME file clipboard format.
- The native client supports pasting clipboard images into chats.
- Aligned Add account with account names and added a boxed plus icon on the right.

### Security

- Pinned CI actions and the downloaded AppImage builder. Documented the client threat model and browser update paths.

## [2.0.0] - 2026-12-29

### Fixed

- Corrected punctuation input in Chromium, including periods being interpreted as Delete.

### Added

- Restored the desktop menu, shortcuts, tray, privacy settings, detached accounts and optional memory saving.

- Local Rust desktop build with a single libadwaita header and embedded Chromium profiles.

### Changed

- Use the Rust launcher for all installs. Removed the old GTK client and its Flatpak build.

## [1.1.0] - 2026-12-16

### Added

- In-app camera: GStreamer capture feeding WhatsApp Web's `getUserMedia`, so
  *Take photo* works with MJPEG webcams that WebKitGTK's capture cannot start.

### Fixed

- Desktop notifications, first-launch window size, tray *Open WhatsApp*
  reopening the last active account.
- Camera capture falls back to video-only when microphone capture fails, and
  the capture polyfill is injected into subframes too.
- WebRTC is enabled where the system WebKitGTK supports it.

## [1.0.0] - 2026-12-15

Initial public release.

### Added

- Native GTK 4 + libadwaita + WebKitGTK 6 wrapper around WhatsApp Web for
  Linux: no Electron, no bundled Chromium.
- Multiple accounts, each with its own persistent login profile and window;
  add/remove accounts from the window menu or `--account`/`--manage-accounts`.
- System tray (StatusNotifier) with per-account unread counts, an adaptive
  monochrome tray icon (white glyph in dark mode, black in light mode), and
  an optional close-to-tray behavior.
- Borderless mode (`Ctrl+Shift+B` or menu) hiding the header bar and window
  border/shadow, with hover-to-reveal header.
- Unread badge in the header bar and window title; system dark/light support.
- Downloads to `~/Downloads`; external links opened in the system browser.
- Camera/microphone/clipboard/notification permissions restricted to
  `whatsapp.com` origins; all other permission requests denied.
- RPM (`whatsapp-1.0.0-1.fc45.noarch.rpm`) and AppImage
  (`WhatsApp-1.0.0-x86_64.AppImage`) release artifacts with `SHA256SUMS`.
- Official WhatsApp glyph icon from the Brand Resource Center.
- DEB packages for amd64 and arm64, and an Arch Linux PKGBUILD; the RPM is noarch.

[Unreleased]: https://github.com/bintangazhar/whatsapp-client-linux/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/bintangazhar/whatsapp-client-linux/releases/tag/v1.1.0
[1.0.0]: https://github.com/bintangazhar/whatsapp-client-linux/releases/tag/v1.0.0
