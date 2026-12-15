# Security Policy

## Reporting a vulnerability

Please **do not** open a public issue for security vulnerabilities.

Report privately through GitHub's
[private vulnerability reporting](https://github.com/bintangazhar/whatsapp-client-linux/security/advisories/new)
(a maintainer will respond there), or contact the maintainer at
bintangazhar444@gmail.com with “SECURITY” in the subject.

Please include: affected version, affected component (app, packaging, tray,
permissions handling, …), reproduction steps, and impact assessment if known.
Never attach your WhatsApp profile/session data to a report.

## Supported versions

Only the latest release receives fixes.

| Version | Supported |
| --- | --- |
| 1.0.x | ✅ |
| < 1.0.0 | ❌ |

## Scope & known limitations

In scope: vulnerabilities in this app's own code and packaging (permission
handling, navigation policy, profile isolation between accounts, tray DBus
surface, installer scripts).

Out of scope: vulnerabilities in WhatsApp Web itself, in WebKitGTK/GTK
upstream, or in Meta's services: please report those to the respective
vendors. As documented in the README's Security section, this wrapper is
only as trustworthy as its (auditable, single-file) source: prefer the RPM
build on Fedora, which keeps WebKit's sandbox enabled and receives distro
security updates; the AppImage bundles frozen libraries and disables the
WebKit sandbox out of necessity.
