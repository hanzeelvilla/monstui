# monstui

A terminal app built with Rust and [ratatui](https://ratatui.rs) to log every
Monster I drink during 2027.

## Requirements

- A recent stable Rust toolchain with support for edition 2024 (1.85 or newer).

## Getting started

```sh
cargo build
cargo run -- --help
```

## Usage

These commands work today and use a local SQLite database.

```sh
# Log a can (date and time default to now)
cargo run -- add "Mango Loco" --price 45

# Log a can after the fact
cargo run -- add "Mango Loco" --price 45 --at "2027-01-03 14:30"

# List logged cans
cargo run -- list

# Add a flavor to the catalog (quote the color: # starts a comment in many shells)
cargo run -- flavor add "Mango Loco" --caffeine 160 --sugar 54 --calories 210 --color "#00a3e0"

# List the catalog
cargo run -- flavor list

# Delete a logged can, using the ID shown by `list`
cargo run -- delete 1

# Delete a flavor that has no logged cans
cargo run -- flavor delete "Mango Loco"
```

| Argument | Meaning |
|---|---|
| `--price` | Price paid for the can (required) |
| `--at` | Date and time as `YYYY-MM-DD HH:MM` (optional, local time) |
| `--caffeine` | Caffeine per can, in mg |
| `--sugar` | Sugar per can, in g |
| `--calories` | Calories per can, in kcal |
| `--color` | Color used by the UI |

### Planned commands

```text
monstui                                 open the TUI
monstui edit <id> [--flavor ...] [--at ...] [--price ...]
monstui flavor edit "<name>" [...]
```

## Features

Planned:

- Flavor catalog: only known flavors can be logged, with suggestions for typos
- Local SQLite storage
- Dashboard with cans, spending, caffeine and streaks
- GitHub-style yearly heatmap
- Stats and yearly recap
- Warning when nearing 400 mg of caffeine a day
- CSV export

## Roadmap

- [ ] v0.1: SQLite, flavor catalog and CLI commands
- [ ] v0.2: TUI with history and form
- [ ] v0.3: dashboard, stats and yearly heatmap
- [ ] v0.4: caffeine warning, collection and CSV export
- [ ] December 2027: Wrapped-style yearly recap

## Project layout

```text
src/main.rs      entry point and command handling
src/cli.rs       command line definition (clap)
src/db.rs        SQLite schema and queries
docs/design.md   rules, data model, commands and stack
docs/status.md   progress and next steps
```

## Documentation

- [Design](docs/design.md)
- [Project status](docs/status.md)
