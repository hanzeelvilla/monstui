# Project status

Last updated: 2026-12-31

## Where we are

- Documentation written.
- Project created with `cargo new` (edition 2024) with the v0.1 dependencies added.
- Initial commit on `main`, pushed to `origin`.
- CLI in `src/cli.rs` parses `add` (with `--at`), `list`, `flavor add` and
  `flavor list`.
- SQLite schema in `src/db.rs`; `flavor add` saves to the database and
  `flavor list` shows the catalog as a table. `add` and `list` only print.

## Next step

Continue v0.1:

1. Implement `add`, then `list`.
2. Add the `edit` and `delete` commands, including `flavor edit` and
   `flavor delete`.

## Roadmap

Goal: have v0.1 ready by January 1, 2027.

- [ ] v0.1: SQLite, flavor catalog, and the `add`, `list`, `edit`, `delete` and
      `flavor` commands
- [ ] v0.2: TUI with history and form
- [ ] v0.3: dashboard, stats and yearly heatmap
- [ ] v0.4: caffeine warning, collection and CSV export
- [ ] December 2027: Wrapped-style yearly recap
