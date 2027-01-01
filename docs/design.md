# Design

## Principle

Logging a can must take under 5 seconds: only the flavor and the price are
required, everything else is filled in automatically or optional.

## Rules

- **Only catalog flavors can be logged.** An unknown flavor is rejected and the
  app suggests the closest matches.
- **New flavors are added to the catalog first**, with their own command.
- **Flavor names are stored as slugs.** Any name typed by the user is trimmed,
  lowercased and its spaces are replaced with hyphens (`Ultra White` becomes
  `ultra-white`), both when adding a flavor and when looking one up. The slug is
  also what the app displays.
- **All cans are 473 ml.** Size is a single constant, not a stored field.
- **Caffeine is set per flavor**, taken from the can label. It varies between
  flavors.
- **Date and time default to now** (local time) and can be given explicitly to
  log a can after the fact.
- **Entries can be edited and deleted.**
- **Price is always given when logging.** It depends on where the can is bought,
  not on the flavor.
- **Caffeine lives only in the catalog.** Entries read it from their flavor, so
  editing a flavor also updates the history.
- A flavor that has entries cannot be deleted.

## Data

### Flavor (catalog)

| Field       | Required  | Notes                     |
| ----------- | --------- | ------------------------- |
| id          | automatic |                           |
| name        | yes       | unique slug               |
| caffeine_mg | yes       | per can                   |
| sugar_g     | yes       | per can, 0 for sugar-free |
| calories    | yes       | per can                   |
| color       | yes       | used by the UI            |

### Entry (one can)

| Field    | Required  | Default |
| -------- | --------- | ------- |
| id       | automatic |         |
| flavor   | yes       |         |
| drunk_at | no        | now     |
| price    | yes       |         |

## Commands

```text
monstui add "mango loco" --price 45
monstui add "mango loco" --price 45 --at "2027-01-03 14:30"
monstui list
monstui edit <id> [--flavor ...] [--at ...] [--price ...]
monstui delete <id>
monstui flavor add "<name>" --caffeine <mg> --sugar <g> --calories <kcal> --color <color>
monstui flavor list
monstui flavor edit "<name>" [--name ...] [--caffeine ...] [--sugar ...] [--calories ...] [--color ...]
monstui flavor delete "<name>"
```

Running `monstui` with no command opens the TUI.

## TUI features

- Dashboard: cans this year, total spent, caffeine today, Monster-free streak
- GitHub-style yearly heatmap
- Stats: favorite flavor, cans per month, typical hour and day, year-end projection
- History with filters, editing and deletion
- Monster logo on the dashboard
- Configurable color theme
- Collection of tried and pending flavors
- Warning when nearing 400 mg of caffeine a day (FDA reference for healthy adults)
- Yearly recap

## Dashboard figures

- Cans and money spent count the current calendar year.
- The Monster-free streak is the number of days since the last can: 0 if there
  is one today, 1 if the last one was yesterday.

## Dashboard layout

- The claw logo, drawn with braille characters, is on the left.
- The four figures are a 2×2 grid of cards with large digits.
- Below them, the latest cans, each marked with its flavor color.
- The heatmap takes the full width at the bottom. A day shows `▒` for one can,
  `▓` for two and `█` for three or more, in the theme color.
- In small terminals the logo shrinks or hides, the digits become plain text
  and the heatmap shows only the latest weeks that fit or hides.

## Stats

- Everything counts the current calendar year only.
- The screen shows the favorite flavor, projected cans and spend, cans per
  month, and the typical weekday and hour.
- The favorite flavor is the one with most cans; a tie goes to the most
  recently drunk.
- The projection is the daily average so far times the days of the year. It
  shows `-` during the first 7 days.
- The typical day and hour are the most repeated ones.
- In small terminals the charts shrink, and the day and hour charts hide.

## Screens and navigation

- The home screen is the history in v0.2 and the dashboard from v0.3 on.
- Screens are switched with tabs, using the `1`, `2` and `3` keys.
- The add and edit form is a popup over the current screen, so a can can be
  logged from anywhere.
- In the form the flavor is picked from the catalog with the left and right
  keys, not typed.
- In the form the date is optional; left empty, it means now.
- The history can be filtered by flavor and by month, combined. `f` opens a
  popup where both are picked with the left and right keys.

## Theme

- The theme takes its color from a catalog flavor.
- The user picks that flavor in a popup; it never changes on its own.
- The choice is saved in a configuration file.
- `t` opens the popup from any screen; the flavor is picked with the left and
  right keys.
- The file stores the flavor name, so changing that flavor's color updates the
  theme.
- The default theme is white, also used if the flavor no longer exists or its
  color is not a color name or a `#RRGGBB` value.

## Stack

SQLite for storage.

| Purpose               | Crate                          |
| --------------------- | ------------------------------ |
| UI                    | `ratatui`                      |
| Keyboard and terminal | `crossterm`                    |
| Database              | `rusqlite` (`bundled` feature) |
| Dates                 | `time`                         |
| CLI commands          | `clap` (`derive` feature)      |
| Errors                | `color-eyre`                   |
| Configuration         | `serde` + `toml`               |
| Data paths            | `directories`                  |
| Text inputs           | `tui-input`                    |
| Flavor suggestions    | `nucleo-matcher`               |
| Export                | `csv`                          |

No `tokio`: it is a local app.
