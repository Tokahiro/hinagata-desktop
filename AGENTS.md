# Working in this repository

A template for a desktop program: a Rust core in a Tauri 2 window, and a TypeScript front end. The
example splits shared household expenses. [docs/running.md](docs/running.md) says how to run it.

## Check

```
cargo xtask check    # everything except the end-to-end test
cargo xtask e2e      # the real window, after a change to the front end or crates/desktop (Linux only)
```

Bun must have the version in `web/package.json`. The crate `desktop` compiles only if `web/app/dist`
exists: before you run cargo directly, run `bun install` and `bun run build` in `web/`. `check` does
both. It skips cargo-deny if it is not installed, and says so at the end.

CI runs both commands on Linux. On Windows and macOS it runs only `check`, and only after a push to
`main`. Start it by hand before you merge a change that depends on the operating system.

## Architecture

Dependencies point inward only. [docs/architecture.md](docs/architecture.md) describes the rings.
`xtask/src/arch.rs` checks them: change it only together with a decision in [docs/adr](docs/adr).

| Rust | TypeScript |
|---|---|
| domain ← application ← adapter ← root ← desktop | presentation ← adapter ← ui |

## Adding a use case

Work from the domain outward. Files are named after the feature (`people`, `expenses`, `balances`).

1. `crates/domain/src/<feature>.rs`: the rule. Tests: `<feature>/tests.rs`.
2. `crates/application/src/ports.rs`, only if the store needs a new method. Then also the contract
   test (`crates/adapter-memory/src/contract.rs`) and the stores in `adapter-memory` and
   `adapter-sqlite`.
3. `crates/application/src/<feature>.rs`: the use case. Tests: `tests/use_cases.rs`.
4. `crates/desktop/src/<feature>.rs`: the command. Add its name in three more places: `with_commands`
   in `src/lib.rs`, the list in `build.rs`, and `allow-<name>` in `capabilities/main.json`. Tests:
   `tests/commands.rs`.
5. `cargo xtask types` generates the TypeScript types. Commit the result.
6. `web/packages/presentation/src`: the input, the effect and the view (`inputs.ts`, `effects.ts`,
   `screen.ts` and the folder of the feature), and exports in `index.ts`. Tests: `tests`.
7. `web/packages/adapter-tauri/src/calls.ts`: the call, and its export in `index.ts`. Tests:
   `tests/calls.test.ts`.
8. `web/app/src/program.ts` runs the effect, and a component in `web/app/src/<feature>` renders it.
9. `web/e2e/program.spec.ts`: use the command once. No other check compares the name in `calls.ts`
   with the one in Rust.

Other changes:

- **Errors:** `crates/application/src/error.rs`, `crates/desktop/src/problem.rs`, then
  `cargo xtask types` and `web/packages/adapter-tauri/src/failure.ts`. If the error needs its own
  text: `Failure` in `effects.ts`, and `form.ts` or `expenses/removal.ts` in `presentation`.
- **Limits**, such as the length of a name: the constants in `domain` and in `presentation`. A test
  in `crates/desktop/tests/limits.rs` compares them. Also the comments on `NewPerson` and
  `NewExpense` in `crates/desktop/src`, then `cargo xtask types`.
- **Tables:** a new file in `crates/adapter-sqlite/migrations`, listed in `src/migrations.rs`. Never
  change a released migration.
- **Packages:** name the ring in the manifest, and add the package to the tables in
  docs/architecture.md. A web package also goes into `references` in `web/tsconfig.json`. Otherwise
  `bun check` skips it.
- **Crates that depend on `tauri` or `tokio`:** add them to `wrappers` in `deny.toml`.

## Conventions

- Amounts are whole cents everywhere.
- Commands are `async` and run their use case with `AppState::run`. A synchronous command runs on
  the main thread and freezes the window.
- The window gets only the permissions it needs. Do not add `core:default`.
- Components contain no domain rules, and no texts that depend on one. Both belong in
  `presentation`.
- Every effect with an answer must send it, also after an error. Otherwise the form stays in
  "saving".
- `<For>` over rows with an id has `keyed={(row) => row.id}`. The API of Solid 2 differs from
  Solid 1: read `web/app/node_modules/solid-js/CHEATSHEET.md` first.
- An error message tells the user what to do. The cause of a store error goes to the log only, and
  to the dialog after a failed start.
- No options, layers or packages for later. A choice between real options gets a short ADR.
- Use the standard technical term. Do not invent a name where one exists.
- Comments explain why, not what. Write plain English in short sentences.
- Commits: `type(scope): description`.
