Name:           whatsapp
Version:        1.1.0
Release:        1%{?dist}
Summary:        WhatsApp for Linux (GTK 4 + WebKitGTK)
License:        MIT
URL:            https://web.whatsapp.com
BuildArch:      noarch
Source0:        whatsapp-%{version}.tar.gz

Requires:       python3
Requires:       python3-gobject
Requires:       gtk4
Requires:       libadwaita
Requires:       webkitgtk6.0
Requires:       gstreamer1
Requires:       gstreamer1-plugins-base
Requires:       gstreamer1-plugins-good
Requires:       adwaita-icon-theme

# No compilation needed: the app is a PyGObject program using system libraries.
%description
A native Linux app wrapping WhatsApp Web with GTK 4,
libadwaita and WebKitGTK 6. Persistent login profile, system dark/light
style, downloads to ~/Downloads, external links in the system browser,
and unread count in the title bar. No Electron, no bundled Chromium.

%prep
%setup -q

%build
# nothing to build

%install
install -Dm755 whatsapp %{buildroot}%{_bindir}/whatsapp
install -Dm644 data/com.whatsapp.desktop \
    %{buildroot}%{_datadir}/applications/com.whatsapp.desktop
install -Dm644 data/com.whatsapp.desktop.svg \
    %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/com.whatsapp.desktop.svg
install -Dm644 data/com.whatsapp.desktop-symbolic.svg \
    %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/com.whatsapp.desktop-symbolic.svg
install -Dm644 data/com.whatsapp.desktop.png \
    %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/com.whatsapp.desktop.png
install -Dm644 data/com.whatsapp.desktop.metainfo.xml \
    %{buildroot}%{_datadir}/metainfo/com.whatsapp.desktop.metainfo.xml
install -Dm644 README.md %{buildroot}%{_docdir}/whatsapp/README.md

%files
%license LICENSE
%doc README.md
%{_bindir}/whatsapp
%{_datadir}/applications/com.whatsapp.desktop
%{_datadir}/icons/hicolor/scalable/apps/com.whatsapp.desktop.svg
%{_datadir}/icons/hicolor/scalable/apps/com.whatsapp.desktop-symbolic.svg
%{_datadir}/icons/hicolor/256x256/apps/com.whatsapp.desktop.png
%{_datadir}/metainfo/com.whatsapp.desktop.metainfo.xml

%changelog
* Wed Dec 16 2026 Bintang Azhar <bintangazhar444@gmail.com> - 1.1.0-1%{?dist}
- In-app camera via GStreamer for MJPEG webcams; video-only fallback
  when microphone capture fails.
- Restored desktop notifications, first-launch window size, and tray
  Open WhatsApp reopening the last active account.
- WebRTC enabled where the system WebKitGTK supports it.
* Tue Dec 15 2026 Bintang Azhar <bintangazhar444@gmail.com> - 1.0.0-1%{?dist}
- Initial public release (Semantic Versioning: https://semver.org/).
- Native GTK 4 + libadwaita + WebKitGTK 6 wrapper around WhatsApp Web
  for Linux; no Electron, no bundled Chromium.
- Multiple accounts with separate persistent login profiles.
- System tray (StatusNotifier) with a monochrome adaptive icon
  (white in dark mode, black in light mode) and close-to-tray option.
- Borderless mode (Ctrl+Shift+B), dark/light following the system,
  camera/mic/clipboard/notification permissions restricted to
  whatsapp.com origins, downloads to ~/Downloads, unread badge.
- Official WhatsApp glyph icon from the Brand Resource Center.
- DEB packages for amd64 and arm64, an Arch Linux PKGBUILD, and an
  AppImage for other distributions. The RPM is noarch.
