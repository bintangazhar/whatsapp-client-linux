# Native attachment regression checks

Use an isolated desktop for automated tests because they replace the clipboard.
The smoke test requires a new data directory under /tmp and access to WhatsApp Web.
Run from the repository root after building the native client.

```sh
cargo test --locked --manifest-path native/Cargo.toml
cargo build --locked --manifest-path native/Cargo.toml
XDG_DATA_HOME=$(mktemp -d) WA_NATIVE_SMOKE=1 WA_TEST_ATTACHMENTS=1 native/target/debug/whatsapp-native --no-tray
XDG_DATA_HOME=$(mktemp -d) WA_NATIVE_SMOKE=1 WA_TEST_ATTACHMENTS=1 WA_TEST_GNOME=1 native/target/debug/whatsapp-native --no-tray
```

Check for three PASS lines per run. The probe decodes the PNG and checks two
file names and their contents through a composer paste handler. A timeout is a
failure even if the process exits successfully.

## Signed-in verification

Use your own “Message yourself” conversation and harmless samples. Cancel each
preview and discard the draft before starting the next case. Do not send.

1. Copy a screenshot and press Ctrl+V in the composer.
2. Copy a local image file in a file manager and press Ctrl+V.
3. Repeat with a text document whose name contains spaces.
4. Test a file source offering only `x-special/gnome-copied-files`.
5. Drag an image into the conversation from another window.
6. Repeat with a document.

For each case, verify the image or filename, the caption editor and the send
control in WhatsApp itself. A drag cursor or a DOM event alone cannot establish
that the attachment reached the preview. Check that cancelling restores the
original conversation without sending anything.
