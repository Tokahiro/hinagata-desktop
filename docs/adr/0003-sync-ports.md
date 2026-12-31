# ADR 3: Synchronous ports

Accepted, 2026-12-25.

## Context

The store is an SQLite file, and the SQLite API is blocking. Tauri runs a synchronous command on the
main thread, so a slow call would freeze the window.

## Options

- **Async ports with sqlx.** A trait with `async fn` does not work with `dyn`: the ports would need
  boxed futures or generics in every ring except the domain. The SQLite driver of sqlx also runs its
  blocking calls on a thread.
- **Synchronous ports with rusqlite.** The use cases are ordinary functions, and their tests need no
  async runtime. Each call occupies a thread while it waits for the store, which does not matter for
  one user.

## Decision

Synchronous ports. `AppState::run` in `crates/desktop` runs each use case with `spawn_blocking`.

## When to change it

Consider async ports when many calls wait for a slow service at the same time, such as an API on the
network. The change affects every use case, store and command, but not the domain.
