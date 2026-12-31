# Project status

Last updated: 2026-12-31

## Where we are

- Documentation written.
- Project created with `cargo new` (edition 2024) with the v0.1 dependencies added.
- Initial commit on `main`, pushed to `origin`.
- CLI in `src/cli.rs` parses `add` (with `--at`), `list`, `delete`, `flavor add`,
  `flavor list` and `flavor delete`.
- SQLite schema in `src/db.rs`; `add`, `list`, `delete`, `flavor add`,
  `flavor list` and `flavor delete` work against the database.

## Next step

Continue v0.1:

1. Add the `edit` and `flavor edit` commands.
2. Suggest the closest matches when a flavor is unknown.

## Roadmap

Goal: have v0.1 ready by January 1, 2027.

- [ ] v0.1: SQLite, flavor catalog, and the `add`, `list`, `edit`, `delete` and
      `flavor` commands
- [ ] v0.2: TUI with history and form
- [ ] v0.3: dashboard, stats and yearly heatmap
- [ ] v0.4: caffeine warning, collection and CSV export
- [ ] December 2027: Wrapped-style yearly recap
