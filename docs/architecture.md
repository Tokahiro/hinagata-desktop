# Architecture

The program follows the onion architecture. Dependencies point inward only: the domain rules do not
know the database, the window or the front end.

`cargo xtask arch-check` checks the manifests of all packages against the rules in
`xtask/src/arch.rs`. The tables below show the same rules, but no check compares them with the code.
`cargo xtask check` runs `arch-check` too.

Decisions: [the stack](adr/0001-stack.md), [Solid 2](adr/0002-solid.md),
[synchronous ports](adr/0003-sync-ports.md), [command types](adr/0004-types.md).

## Rings

```
Rust                                TypeScript (web/)
┌───────────────────────────────┐   ┌───────────────┐
│ desktop                       │   │ ui            │
│                               │   ├───────────────┤
│                               │◄──│ adapter       │
├───────────────────────────────┤   ├───────────────┤
│ root                          │   │ presentation  │
├───────────────────────────────┤   └───────────────┘
│ adapter                       │
├───────────────────────────────┤
│ application                   │
├───────────────────────────────┤
│ domain                        │
└───────────────────────────────┘

◄──  Tauri commands
```

The two languages share no code. `desktop` provides the commands, and `adapter-tauri` calls them.

### Rust

| Ring | Packages | Can depend on | External crates |
|---|---|---|---|
| `domain` | `domain` | nothing | none |
| `application` | `application` | `domain` | only `thiserror` |
| `adapter` | `adapter-sqlite`, `adapter-memory` | `domain`, `application` | any |
| `root` | `app` | `domain`, `application`, `adapter` | any |
| `desktop` | `desktop` | `domain`, `application`, `root` | any |
| `tool` | `xtask` | nothing | any |

`deny.toml` limits which crates can use Tauri, tokio and rusqlite.

### TypeScript

| Ring | Packages | Can depend on | External packages |
|---|---|---|---|
| `presentation` | `@app/presentation` | nothing | none |
| `adapter` | `@app/adapter-tauri` | `presentation` | only `@tauri-apps/api` |
| `ui` | `@app/web` | `presentation`, `adapter` | any |

The rules apply to runtime dependencies. Tests and the build can use any external package. In
`presentation` and the adapters, a lint rule keeps those out of `src`.

Each package names its ring in its manifest: `[package.metadata.app] ring = "adapter"` in
Cargo.toml, `"app": { "ring": "adapter" }` in package.json.

## Responsibilities

**domain:** the rules. It validates names, amounts and expenses, splits an expense, and calculates
the balances and the settlement. All functions are pure.

**application:** one method on `UseCases` for each use case, and the ports `HouseholdStore` and
`Clock`. The caller supplies the ids. `Error` lists every way a use case can fail, and `desktop`
maps it to a `Problem`. In `domain` and `application`, Clippy rejects the clock and
thread functions that `clippy.toml` lists.

**adapter:** implements a port, or calls the commands.

- `adapter-sqlite` stores the data in an SQLite file.
- `adapter-memory` has the fakes for tests, and the contract test that every `HouseholdStore` must
  pass (`adapter_memory::contract`).
- `adapter-tauri` calls the commands and maps their errors.

**root:** `app` opens the store and creates the use cases.

**desktop:** the window, its capabilities and the commands. Each command runs one use case and has
its own types ([ADR 4](adr/0004-types.md)). The store opens before the window, so no command can run
without it. If the start fails, a dialog shows the error. Only one instance runs at a time: a second
start focuses the window of the first.

**presentation:** the state of the front end, as plain data. An input goes in, a view and a list of
effects come out. It uses no browser API and no UI library.

**ui:** renders the view, sends the inputs, and runs the effects on the adapter.

**tool:** `xtask`, the checks of this repository.

## Other rules

- Unit tests are in files of their own: `tests.rs` or `tests/` in Rust, `*.test.ts` in TypeScript.
- Code of one feature (people, expenses, balances) is in a file or folder with the name of that
  feature. No check covers this.
- `web/.oxlintrc.json` has the rules for the front end: no relative import into another package, no
  clock and no random numbers in `presentation`, and `keyed` on each `<For>`.
