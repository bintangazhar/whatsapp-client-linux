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
- relevant terminal output with personal information removed.

Never attach your profile directories or QR codes:
they contain your session.

## Development setup

Install Rust, Cargo, GTK4 and libadwaita development packages. Run `cargo test --locked`
and launch `./whatsapp` to exercise the affected flow. Format Rust code with
`cargo fmt`. See [Build and test](README.md#build-and-test) for packaging.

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
backward-compatible fixes. Maintainers cut releases from `vX.Y.Z` tags.
