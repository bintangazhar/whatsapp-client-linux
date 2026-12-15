# Contributing

Thanks for your interest in improving WhatsApp for Fedora Workstation!
Contributions of all kinds are welcome: bug reports, documentation,
packaging, and code.

## Ground rules

- Be kind and respectful. Assume good intent.
- Keep changes focused: one concern per pull request.
- This is an **unofficial** community wrapper around WhatsApp Web. Please don't
  open issues asking for official Meta features (e.g. native voice-call stacks
  beyond what WhatsApp Web provides): those belong upstream.

## Reporting bugs

Please file an issue with:

- Fedora version (`cat /etc/os-release`) and desktop environment,
- how you installed (RPM / AppImage / local / from source) and app version
  (`whatsapp --version`),
- steps to reproduce, expected vs. actual behavior,
- relevant log output (run `WHATSAPP_DEBUG=1 whatsapp` for extra detail).

Never attach your profile directories (`~/.local/share/whatsapp/`) or QR codes:
they contain your session.

## Development setup

Runtime requirements (Fedora 45 Workstation already ships these):

```bash
sudo dnf install python3 python3-gobject gtk4 libadwaita webkitgtk6.0
```

Run straight from the checkout:

```bash
./whatsapp
```

Install per-user (`~/.local`) with `./install-local.sh`. For packaging work see
[Building](README.md#development) in the README.

## Code style

- The app is a **single-file Python 3 program** (`whatsapp`) built on
  PyGObject (GTK 4 / libadwaita / WebKitGTK 6). Keep it that way: no new
  runtime dependencies without discussion, no minified or generated code in
  the main file.
- Prefer small, clear functions; type hints where they aid readability;
  `from __future__ import annotations` is already enabled.
- User-facing strings are English (matching the upstream UI language).
- Verify your change actually runs: launch the app and exercise the affected
  path (e.g. multi-account, tray, borderless) before submitting.
- Security-sensitive defaults matter here (permissions, storage, external
  links). If your change touches them, explain the reasoning in the PR.

## Pull requests

1. Fork and branch from `main` (branch name: `feat/…`, `fix/…`, `docs/…`).
2. Make your change; add a line to the *Unreleased* section of
   [CHANGELOG.md](CHANGELOG.md).
3. Ensure `./whatsapp` still launches and, if you touched packaging,
   `./packaging/build-rpm.sh` still succeeds.
4. Write a clear PR description: what changed and why, screenshots for UI
   changes if possible.

## Versioning

Releases follow [Semantic Versioning](https://semver.org/): MAJOR for
incompatible changes, MINOR for backward-compatible features, PATCH for
backward-compatible fixes. Maintainers cut releases from `vX.Y.Z` tags:
see *Versioning & releasing* in the README.
