# Security

The program is for one user on one machine. It opens no port and sends nothing over the network. The
webview itself can: on Windows, WebView2 sends [diagnostic
data](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy) to Microsoft.

## What the program does

- The domain validates every value from the front end: names, amounts and ids.
- The window can call only the commands in `crates/desktop/capabilities/main.json`, and an internal
  command of Tauri that fetches large messages. It has no access to files or other programs.
- A strict Content-Security-Policy lets the page load and run only the files of the program.
- The program writes the cause of an internal error to the log, not to the window. Only the dialog
  after a failed start shows it.

CI checks the Rust dependencies for known vulnerabilities with cargo-deny. It does not check the npm
packages.

## Known limits

- **The installers are not signed.** Users cannot verify who built an installer, and Windows and
  macOS warn about it or block it. Send it directly to people who know you. For macOS,
  [Apple's page](https://support.apple.com/en-us/102445) says how to open such a program.
- **No automatic updates.** Tell your users when there is a new version.
- The webview gets its security updates from the system: through WebView2, macOS, or the Linux
  distribution. The AppImage contains its own WebKitGTK, so it needs a new AppImage for each update.
- No rule prevents the window from opening another page. The program never does that, and such a
  page could not call any command of the program.
- The data and the log are not encrypted.
