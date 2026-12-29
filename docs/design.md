# Design

## Principle

Logging a can must take under 5 seconds: only the flavor and the price are
required, everything else is filled in automatically or optional.

## Rules

- **Only catalog flavors can be logged.** An unknown flavor is rejected and the
  app suggests the closest matches.
- **New flavors are added to the catalog first**, with their own command.
- **All cans are 473 ml.** Size is a single constant, not a stored field.
- **Caffeine is set per flavor**, taken from the can label. It varies between
  flavors.
- **Date and time default to now** (local time) and can be given explicitly to
  log a can after the fact.
- **Entries can be edited and deleted.**
- **Price is always given when logging.** It depends on where the can is bought,
  not on the flavor.
- **Caffeine is copied into each entry**, so editing the catalog does not change
  the history.
- A flavor that has entries cannot be deleted.

## Data

### Flavor (catalog)

| Field | Required | Notes |
|---|---|---|
| id | automatic | |
| name | yes | unique, case-insensitive |
| line | yes | Original, Ultra, Juice, Java... |
| caffeine_mg | yes | per can |
| sugar_g | no | per can |
| calories | no | perV can |
| color | no | used by the UI |

### Entry (one can)

| Field | Required | Default |
|---|---|---|
| id | automatic | |
| flavor | yes | |
| drunk_at | no | now |
| price | yes | |
| caffeine_mg | automatic | copied from the flavor |
| rating | no | empty (1-5) |
| place | no | empty |
| reason | no | empty |
| note | no | empty |

## Commands

```text
monstui add "mango loco" --price 45
monstui add "mango loco" --price 45 --at "2027-01-03 14:30"
monstui list
monstui edit <id> [--flavor ...] [--at ...] [--price ...]
monstui delete <id>
monstui flavor add "<name>" --line <line> --caffeine <mg>
monstui flavor list
monstui flavor edit "<name>" [...]
monstui flavor delete "<name>"
```

`add` and `edit` also accept `--rating`, `--place`, `--reason` and `--note`.
Running `monstui` with no command opens the TUI.

## TUI features

- Dashboard: cans this year, total spent, caffeine today, Monster-free streak
- GitHub-style yearly heatmap
- Stats: favorite flavor, cans per month, typical hour and day, year-end projection
- History with filters, editing and deletion
- Collection of tried and pending flavors
- Warning when nearing 400 mg of caffeine a day (FDA reference for healthy adults)
- Yearly recap

## Stack

SQLite for storage.

| Purpose | Crate |
|---|---|
| UI | `ratatui` |
| Keyboard and terminal | `crossterm` |
| Database | `rusqlite` (`bundled` feature) |
| Dates | `time` |
| CLI commands | `clap` (`derive` feature) |
| Errors | `color-eyre` |
| Configuration | `serde` + `toml` |
| Data paths | `directories` |
| Text inputs | `tui-input` |
| Flavor suggestions | `nucleo-matcher` |
| Export | `csv` |

No `tokio`: it is a local app.
