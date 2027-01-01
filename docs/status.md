# Project status

Last updated: 2027-01-01

## Where we are

- Documentation written.
- Project created with `cargo new` (edition 2024) with the v0.1 dependencies added.
- Initial commit on `main`, pushed to `origin`.
- CLI in `src/cli.rs` parses `add` (with `--at`), `list`, `edit`, `delete`,
  `flavor add`, `flavor list`, `flavor edit` and `flavor delete`.
- SQLite schema in `src/db.rs`; `add`, `list`, `delete`, `flavor add`,
  `flavor list` and `flavor delete` work against the database.
- `edit` and `flavor edit` (including rename with `--name`) work; both require at
  least one field to change.
- The TUI (`src/tui.rs`) shows the history as a table with keyboard selection.
- The add and edit popup (`src/tui/form.rs`) works and saves to the database.
  The flavor is picked from the catalog with the left and right keys.
- Cans can be deleted from the history with `d`, after a confirmation popup.
- The history can be filtered by flavor and month with the `f` popup
  (`src/tui/filter.rs`).
- v0.3 started: the TUI has Dashboard and History tabs (`1` and `2`). The
  dashboard is the home screen.
- The dashboard (`src/tui/dashboard.rs`) shows cans this year, total spent,
  caffeine today and the Monster-free streak.
- The dashboard has the logo, large digits, the latest cans and the yearly
  heatmap (modules in `src/tui/dashboard/`).
- The stats screen (`src/tui/stats.rs`, tab `3`) is done.
- The `t` popup (`src/tui/theme.rs`) sets the color theme, saved to
  `config.toml` by `src/config.rs`.

## Next step

Start v0.4: caffeine warning, collection and CSV export.

## Roadmap

Goal: have v0.1 ready by January 1, 2027.

- [x] v0.1: SQLite, flavor catalog, and the `add`, `list`, `edit`, `delete` and
      `flavor` commands
- [x] v0.2: TUI with history and form
- [x] v0.3: dashboard, stats, yearly heatmap, logo and color theme
- [ ] v0.4: caffeine warning, collection and CSV export
- [ ] December 2027: Wrapped-style yearly recap
- [ ] Postponed, no version yet: suggest the closest matches when a flavor is
      unknown
