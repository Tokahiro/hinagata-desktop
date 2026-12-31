# Running

## Requirements

You need [rustup](https://rustup.rs), Bun in the version in `web/package.json`, and the system
packages for Tauri. rustup installs the correct Rust version.

| System | Also install |
|---|---|
| Windows | The Microsoft C++ Build Tools with "Desktop development with C++". WebView2 is part of Windows 11. |
| macOS | `xcode-select --install` |
| Ubuntu, Debian | `sudo apt install build-essential file libwebkit2gtk-4.1-dev` |

## Program

```
bun install --cwd web
bun run --cwd web build
cargo run -p desktop
```

The build embeds the front end in the program, so repeat `bun run --cwd web build` after a change in
`web/`. To work on the front end, use this command instead. It reloads after each change:

```
bun run --cwd web tauri dev --config crates/desktop/tauri.dev.json
```

Only one instance can run at a time. If an installed version is open, `cargo run` only focuses its
window.

**Both commands use the data of an installed version,** and a new migration changes it. To keep your
data safe, set `EXPENSES_DATA_DIR` to the absolute path of another folder first. In PowerShell:
`$env:EXPENSES_DATA_DIR = "C:\Temp\expenses"`.

## Data and log

The data is in the SQLite file `household.db`, in the folder `com.example.expenses`:

| System | Data | Log |
|---|---|---|
| Windows | `%LOCALAPPDATA%\com.example.expenses` | `logs` in the same folder |
| macOS | `~/Library/Application Support/com.example.expenses` | `~/Library/Logs/com.example.expenses` |
| Linux | `~/.local/share/com.example.expenses` | `logs` in the same folder |

On Linux and macOS, a new folder is open to your user only. An existing folder keeps its permissions.

Close the program before you copy the file.

`EXPENSES_DATA_DIR` sets another data folder. It does not change the log folder.

On Windows, the uninstaller keeps the data and the log unless the user selects **Delete the
application data**.

## Tests

```
cargo xtask check    # everything except the end-to-end test
cargo xtask e2e      # tests the real program in its window, on Linux only
```

`check` also runs cargo-deny if it is installed (`cargo install cargo-deny --locked`). `e2e` needs:

```
sudo apt install webkit2gtk-driver xvfb xdotool dbus-bin dbus-daemon
cargo install tauri-driver --locked
```

## Installers

```
bun run --cwd web tauri build
```

This builds the installers for the current system in `target/release/bundle`: `.exe` on Windows,
`.dmg` on macOS, `.deb` and `.AppImage` on Linux. A Linux installer often does not run on an older
release, so build it on the oldest release that you support.

The workflow `installers.yml` builds all of them. Start it by hand. Its `.dmg` is for Apple silicon
only.

**The installers are not signed.** Windows and macOS warn about them or block them. Read
[SECURITY.md](../SECURITY.md).

The program in the `.dmg` has an ad-hoc signature, because Apple silicon [requires a
signature](https://v2.tauri.app/distribute/sign/macos/#ad-hoc-signing). It does not say who built
the program.
