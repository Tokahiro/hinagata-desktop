# ADR 1: Tauri 2, with Rust for the core and TypeScript for the front end

Accepted, 2026-12-25.

## Context

New desktop programs for Windows, macOS and Linux start from this repository. They store their data
on the machine and need no server. The domain rules must stay independent of the window and the
database, and a check must enforce that. At most two languages.

## Options

- **Electron.** It includes Chromium, so the front end looks the same on each system. But the main
  process is JavaScript, so a Rust core needs a native module, a second process or WebAssembly.
- **Slint.** The front end is written in Slint's own language and compiled into the program,
  without a webview. But it cannot share the front end with the web template. For a program that
  works closely with Windows or must draw very fast, the owner prefers Slint.
- **The web template as an installed web app**
  ([hinagata-web](https://github.com/Tokahiro/hinagata-web)). It needs a server, and a browser
  limits the access to files and system services.
- **Tauri 2.** A Rust program that uses the webview of the system. It shares the inner rings and
  most of the front end with the web template, limits what the window can call, and builds
  installers for all three systems.

## Decision

Tauri 2. Only `desktop` and `adapter-tauri` depend on it. The front end uses
[Solid 2](0002-solid.md). The front end calls Rust through commands, and their types are
[generated](0004-types.md).

## Consequences

- **Each system has a different webview.** Test the front end on each. The end-to-end test covers
  WebKitGTK only.
- **WebKitGTK can fail on Linux.** Tauri documents blank windows and crashes, mostly with NVIDIA
  cards, and lists [workarounds](https://v2.tauri.app/develop/debug/linux-graphics/).
- **Memory.** With an empty page on Ubuntu 24.04 and WebKitGTK 2.52.6, the release program and its
  webview processes use 342 MB (the sum of their PSS, measured on 2026-12-27).
- **The AppImage is 79 MiB,** because it contains the webview. The deb is 4 MiB (both built on
  Ubuntu 24.04 on 2026-12-27).
