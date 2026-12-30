# Project status

Last updated: 2026-12-30

## Where we are

- Documentation written.
- Project created with `cargo new` (edition 2024); `clap` and `time` added.
- Initial commit on `main`, pushed to `origin`.
- CLI in `src/cli.rs` parses `add` (with `--at`), `list`, `flavor add` and
  `flavor list`; it compiles, but nothing is stored yet.

## Next step

Continue v0.1:

1. Add the `color-eyre`, `rusqlite` and `directories` dependencies.
2. Create the SQLite schema in `src/db.rs`.
3. Implement `flavor add` and `flavor list`, then `add` and `list`.
4. Add the `edit` and `delete` commands.

## Roadmap

Goal: have v0.1 ready by January 1, 2027.

- [ ] v0.1: SQLite, flavor catalog, and the `add`, `list`, `edit`, `delete` and
      `flavor` commands
- [ ] v0.2: TUI with history and form
- [ ] v0.3: dashboard, stats and yearly heatmap
- [ ] v0.4: caffeine warning, collection and CSV export
- [ ] December 2027: Wrapped-style yearly recap
