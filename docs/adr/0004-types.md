# ADR 4: ts-rs generates the types of the commands

Accepted, 2026-12-25.

## Context

The front end calls the commands of `crates/desktop` by name, with JSON values. Neither compiler
sees the other side, so a check must fail when a field is renamed on one side only.

## Options

- **tauri-specta** generates the types and the calls. At the time of this decision, its version for
  Tauri 2 was a release candidate with a changing API.
- **OpenAPI**, as in the web template, describes HTTP paths and status codes. Commands have neither.
- **Types by hand** need no tool, but nothing reports a difference.
- **ts-rs** generates a TypeScript type for each Rust type with its derive macro. It does not know
  the commands, so `calls.ts` contains their names by hand.

## Decision

ts-rs, for the types in `crates/desktop` only. `cargo xtask types` writes
`web/packages/adapter-tauri/src/generated/commands.ts`, and `cargo xtask check` fails if that file
is out of date. The end-to-end test calls every command once, because no other check compares the
names.

ts-rs maps `i64` to `bigint` by default, but JSON contains a `number`. `.cargo/config.toml` sets it
to `number`. A `number` is exact up to 2^53, which is enough for 90 million expenses of the maximum
amount.
