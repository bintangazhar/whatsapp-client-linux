# Security Policy

## Reporting a vulnerability

Please **do not** open a public issue for security vulnerabilities.

Report privately through GitHub's
[private vulnerability reporting](https://github.com/bintangazhar/whatsapp-client-linux/security/advisories/new)
(a maintainer will respond there), or contact the maintainer at
bintangazhar444@gmail.com with “SECURITY” in the subject.

Please include: affected version, affected component (launcher, packaging,
permissions handling, …), reproduction steps, and impact assessment if known.
Never attach your WhatsApp profile/session data to a report.

## Supported versions

Only the latest release receives fixes.

## Scope

Report launcher, installer and profile isolation issues here. Report browser
or WhatsApp Web issues to the respective vendors. The per-user native installer and Arch
binary package bundle Chromium through CEF. Update WhatsApp Linux to update
that runtime. The RPM, DEB, AppImage and Arch source recipes build the launcher.
Keep system Chrome or Chromium updated for those builds and for `--chrome`. Account
sessions are stored in local per-account profile directories. Never attach
those profiles or session data to a security report.
