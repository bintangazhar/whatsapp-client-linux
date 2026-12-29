# Threat model: WhatsApp Linux
<!-- threat-model-format: 1 -->

## System
WhatsApp Linux is an unofficial Rust desktop client for WhatsApp Web.
The native app embeds Chromium through CEF, while a launcher mode can use an installed Chrome or Chromium.
Users operate the app locally and link WhatsApp accounts through WhatsApp Web.
Account sessions are persisted in per-account profile directories under the user's data directory.
The RPM, DEB, AppImage and Arch source recipes ship the launcher. The Arch binary recipe and local installer include CEF.

## Principals
- P1 Remote web content: WhatsApp Web and content displayed by it, including content influenced by other WhatsApp users (assumed). Controls page scripts, URLs and web-originated permission requests.
- P2 Local user: operates the desktop client and controls command-line arguments, account names, settings, profile files, and permission choices.
- P3 Local processes with the user's privileges: may access user-owned files and invoke the app or launcher (assumed). Controls local inputs and environment variables available to those processes.
- P4 Package and build inputs: upstream dependencies, downloaded packaging tools, and CI workflow inputs (assumed). Controls data consumed during builds and release packaging.

## Assets
- A1 WhatsApp account sessions, authentication cookies, and messages stored in local profiles.
- A2 Integrity and separation of each account's profile data.
- A3 User privacy and control over camera, microphone, notifications, location, and downloaded files.
- A4 Integrity of installed application binaries and published packages.
- A5 Availability of the desktop client and the user's local account data.

## Wanted
- W1 (assumed) Remote content must not access host resources or invoke privileged actions beyond the user's explicit permissions. Where: S1. Why: protect local privacy and host integrity.
- W2 (assumed) One account profile must not read, overwrite, or delete another account's session data. Where: S2. Why: protect account isolation.
- W3 (assumed) Untrusted names, paths, and command-line inputs must not escape the intended profile or cause unintended command execution. Where: S2. Why: protect local files and process integrity.
- W4 (assumed) Build and packaging inputs must not silently replace or tamper with shipped application artifacts. Where: S3. Why: protect users receiving releases.
- W5 (assumed) Untrusted content or local input must not cause disproportionate resource use or destructive loss of local session data. Where: S1, S2. Why: protect availability and stored sessions.

## Not wanted

- N1 Issues confined to upstream browser or WhatsApp Web code go to their vendors under `SECURITY.md`. Client integration remains in scope.

## Validation
- V1 A finding must name the lower-trust principal, its controlled input, the source path, the security control crossed, and a concrete affected asset and result.
- V2 Treat behavior that depends on deployment or platform configuration absent from this repository as needing validation, and name the missing fact.
- V3 Use disposable profiles and dummy data for local reproduction. Do not use or expose real WhatsApp session data.
- V4 For a confirmed issue, show the smallest local reproduction that demonstrates the boundary violation. Source review alone is not runtime confirmation.

## Surfaces
### S1 Embedded web content and native browser handlers
- paths: `native/src/**`, `src/header.js`, `src/chrome.rs`
- reached by: P1, P2
- input: web navigation, page content, permission requests, popup requests, downloads, and user permission choices.
- invariants:
  - I1 Main-frame navigation is cancelled unless the URL begins with the WhatsApp Web origin or is exactly `about:blank`. Enforced: `native/src/handlers.rs` `Navigation::on_before_browse`.
  - I2 Camera, microphone, notification, and location requests are restricted to the WhatsApp Web origin and user settings, with an interactive confirmation for allowed requests. Enforced: `native/src/handlers.rs` `Media::on_show_permission_prompt` and `Media::on_request_media_access_permission`.
  - I3 External links are opened only after a user gesture and only for HTTP or HTTPS URLs. Enforced: `native/src/handlers.rs` `external`.
  - I12 The launcher header runs in a separate script world and checks the top frame and origin in `src/chrome.rs` and `src/header.js`.

### S2 Account profiles, launcher, and local settings
- paths: `src/**`, `native/src/**`, `whatsapp`, `data/com.whatsapp.desktop`
- reached by: P2, P3
- input: command-line arguments, account names, local profile contents, settings, and account deletion requests.
- invariants:
  - I4 Account names are validated before profile paths are constructed. Enforced: `src/main.rs` `valid` and `profile`; `native/src/main.rs` account-name validation.
  - I5 Clearing an account requires a user confirmation and refuses to remove a symlinked profile path. Enforced: `native/src/settings.rs` `remove` and `cleanup`.
  - I6 The native browser creates a distinct persistent request context for each account profile. Enforced: `native/src/main.rs` account-opening path and `RequestContextSettings`.

### S3 Build and release pipeline
- paths: `install-local.sh`, `native/install.sh`, `native/build.rs`, `.github/workflows/**`, `packaging/**`, `native/Cargo.toml`, `Cargo.toml`, `Cargo.lock`, `native/Cargo.lock`
- reached by: P4, P2
- input: workflow actions, dependency manifests and lockfiles, packaging scripts, and downloaded build tools.
- invariants:
  - I7 GitHub Actions grants the workflow read-only repository contents permission. Enforced: `.github/workflows/build.yml` top-level `permissions`.
  - I8 CI runs launcher tests with locked dependencies. Enforced: `.github/workflows/build.yml` `cargo test --locked` steps.
  - I9 The downloaded AppImage builder is checked against a pinned SHA-256 before execution. Enforced: `packaging/build-appimage.sh` `APPIMAGETOOL_SHA256` check.
  - I10 CI pins checkout and artifact upload to commits and disables checkout credential persistence in `.github/workflows/build.yml`.
  - I11 The Arch source recipe selects the release commit in `packaging/PKGBUILD`. The binary recipe checks downloaded assets against `sha256sums` in `packaging/arch-bin/PKGBUILD`.

## Global invariants
- G1 Browser session data is stored locally in per-account profile directories. Enforced: `native/src/main.rs` request-context cache paths and `src/main.rs` `profile`.
- G2 The native CEF dependency enables its sandbox feature. Enforced: `native/Cargo.toml` CEF dependency features.
