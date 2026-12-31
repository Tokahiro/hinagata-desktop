# ADR 2: Solid 2 for the front end

Accepted, 2026-12-25.

## Context

`@app/presentation` calculates the whole view as plain data. The UI library only renders it, so it
should be easy to replace. The size matters less than on the web, because the files are on the disk.

## Options

- **React 19:** the most libraries and the most developers. In the
  [js-framework-benchmark](https://krausest.github.io/js-framework-benchmark/2026/chrome158.html) it
  is slower than Solid and Svelte.
- **Vue 3.5:** also slower than Solid in that benchmark.
- **Svelte 5:** about as fast as Solid. It uses its own file format, `.svelte`.
- **Solid 2:** components are TSX files. The web template uses it too, so both share most of the
  front end.

## Decision

Solid 2. Svelte is technically as good. The owner prefers TSX to a separate file format.

Only `web/app` depends on Solid.

## Consequences

- Solid 2 became stable in November 2026, and some libraries support only Solid 1. Check the peer
  dependencies before you add one.
- The view is a new object after each input. A `<For>` without `keyed` therefore rebuilds all rows,
  and the focus is lost. A lint rule requires `keyed`.
