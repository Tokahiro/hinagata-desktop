# hinagata-desktop

[![CI](../../actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)

GitHub template for a desktop program with a Rust core and a TypeScript front end (Solid 2) in a
Tauri 2 window. It comes with a working example program that you replace with your own. Hinagata
(雛形) is Japanese for "template".

![Rings: the domain in the middle, use cases around it, adapters outside. The window uses them.](docs/images/hero.png)

## Features

- Runs on Windows, macOS and Linux. The window is tested on Windows 11 and Ubuntu 24.04, but not yet
  on macOS
- Data in an SQLite file on the same machine, without a server
- The page can call only the commands that one file lists, and its Content-Security-Policy lets it
  load only the files of the program
- Onion architecture: the domain does not depend on the database, the window or the front end.
  `cargo xtask check` enforces this in Rust and in TypeScript
- CI on Linux with formatting, lints, tests and an end-to-end test in the real window. After a push
  to `main` also on Windows and macOS, without the end-to-end test
- A workflow that builds installers: `.exe`, `.dmg`, `.deb` and `.AppImage`
- About 2,300 lines of code, plus tests and the checks in `xtask`

The installers are not signed, and the program does not update itself.
[Not included](docs/not-included.md) lists other parts that are missing, and where to add them. For
a web app, use [hinagata-web](https://github.com/Tokahiro/hinagata-web).

## Getting started

1. Click **Use this template**, then **Create a new repository**.
2. Change the identifier, the name and the icon.
3. Replace the example program, one feature at a time.

[New project](docs/new-project.md) has the details of each step.

## Example program

The example splits shared expenses: people enter what they paid, and the program works out who owes
whom.

![The window of the example: Clara pays Anna 50.25 EUR and Ben 3.00 EUR.](docs/images/example.png)

It needs [rustup](https://rustup.rs), [Bun](https://bun.sh) in the version that `web/package.json`
names, and [what Tauri needs on your system](docs/running.md#requirements).

```sh
bun install --cwd web
bun run --cwd web build
cargo run -p desktop
```

[Running](docs/running.md) covers live reload, the data folder, the tests and the installers.

> [!WARNING]
> Windows and macOS warn about an installer that is not signed, or block it. Read
> [SECURITY.md](SECURITY.md) before you give one to others.

## Documentation

- [New project](docs/new-project.md)
- [Running](docs/running.md)
- [Architecture](docs/architecture.md)
- [Decisions (ADRs)](docs/adr)
- [Not included](docs/not-included.md)
- [Code guide](AGENTS.md)

## License

[GPL-3.0-only](LICENSE). If you give others a program built from this code, it needs the same
license.
