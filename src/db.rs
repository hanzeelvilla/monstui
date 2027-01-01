use std::{collections::HashMap, fs};

use color_eyre::{
    Result,
    eyre::{OptionExt, eyre},
};
use directories::ProjectDirs;
use rusqlite::{Connection, OptionalExtension, Row, types::Type};
use time::{
    Date, OffsetDateTime, PrimitiveDateTime, format_description::BorrowedFormatItem,
    macros::format_description,
};

const DATETIME_FORMAT: &[BorrowedFormatItem] =
    format_description!("[year]-[month]-[day] [hour]:[minute]");

const DATE_FORMAT: &[BorrowedFormatItem] = format_description!("[year]-[month]-[day]");

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS flavors (
        id          INTEGER PRIMARY KEY,
        name        TEXT NOT NULL UNIQUE COLLATE NOCASE,
        caffeine    INTEGER NOT NULL,
        sugar       INTEGER NOT NULL,
        calories    INTEGER NOT NULL,
        color       TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS entries (
        id          INTEGER PRIMARY KEY,
        flavor_id   INTEGER NOT NULL REFERENCES flavors(id),
        price       REAL NOT NULL,
        drunk_at    TEXT NOT NULL
    );
";

pub struct Flavor {
    pub id: i64,
    pub name: String,
    pub caffeine: u32,
    pub sugar: u32,
    pub calories: u32,
    pub color: String,
}

pub struct Entry {
    pub id: i64,
    pub flavor: String,
    pub price: f64,
    pub drunk_at: PrimitiveDateTime,
}

/// Narrows the history; `None` fields match every can
#[derive(Default, PartialEq)]
pub struct Filter {
    pub flavor: Option<String>,
    /// As `YYYY-MM`
    pub month: Option<String>,
}

/// The figures shown on the dashboard
pub struct Summary {
    pub cans_this_year: u32,
    pub spent_this_year: f64,
    pub caffeine_today: u32,
    /// Days since the last can; `None` if there is none yet
    pub free_days: Option<u32>,
}

/// A logged can along with the color of its flavor
pub struct RecentCan {
    pub flavor: String,
    pub color: String,
    pub price: f64,
    pub drunk_at: PrimitiveDateTime,
}

pub fn open() -> Result<Connection> {
    let dirs = ProjectDirs::from("", "", "monstui").ok_or_eyre("No home directory found")?;
    fs::create_dir_all(dirs.data_dir())?;

    let conn = Connection::open(dirs.data_dir().join("monstui.db"))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

fn flavor_from_row(row: &Row) -> rusqlite::Result<Flavor> {
    Ok(Flavor {
        id: row.get("id")?,
        name: row.get("name")?,
        caffeine: row.get("caffeine")?,
        sugar: row.get("sugar")?,
        calories: row.get("calories")?,
        color: row.get("color")?,
    })
}

fn entry_from_row(row: &Row) -> rusqlite::Result<Entry> {
    let text: String = row.get("drunk_at")?;
    let drunk_at = PrimitiveDateTime::parse(&text, DATETIME_FORMAT)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(3, Type::Text, Box::new(e)))?;

    Ok(Entry {
        id: row.get("id")?,
        flavor: row.get("flavor")?,
        price: row.get("price")?,
        drunk_at,
    })
}

/// Current local date and time
pub fn now() -> Result<PrimitiveDateTime> {
    let now = OffsetDateTime::now_local()?;
    Ok(PrimitiveDateTime::new(now.date(), now.time()))
}

pub fn format_datetime(datetime: PrimitiveDateTime) -> Result<String> {
    Ok(datetime.format(DATETIME_FORMAT)?)
}

pub fn find_flavor_by_name(conn: &Connection, name: &str) -> Result<Option<Flavor>> {
    let flavor = conn
        .query_row(
            "SELECT id, name, caffeine, sugar, calories, color FROM flavors WHERE name = ?1",
            [name],
            flavor_from_row,
        )
        .optional()?;
    Ok(flavor)
}

pub fn add_entry(
    conn: &Connection,
    flavor_id: i64,
    price: f64,
    drunk_at: PrimitiveDateTime,
) -> Result<()> {
    let drunk_at = format_datetime(drunk_at)?;

    conn.execute(
        "INSERT INTO entries (flavor_id, price, drunk_at) VALUES (?1, ?2, ?3)",
        (flavor_id, price, drunk_at),
    )?;
    Ok(())
}

pub fn list_flavors(conn: &Connection) -> Result<Vec<Flavor>> {
    let mut stmt = conn
        .prepare("SELECT id, name, caffeine, sugar, calories, color FROM flavors ORDER BY name")?;
    let rows = stmt.query_map([], flavor_from_row)?;

    let flavors = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(flavors)
}

pub fn add_flavor(
    conn: &Connection,
    name: &str,
    caffeine: u32,
    sugar: u32,
    calories: u32,
    color: &str,
) -> Result<()> {
    let result = conn.execute(
        "INSERT INTO flavors (name, caffeine, sugar, calories, color) VALUES (?1, ?2, ?3, ?4, ?5)",
        (name, caffeine, sugar, calories, color),
    );

    match result {
        Ok(_) => Ok(()),
        Err(rusqlite::Error::SqliteFailure(e, _))
            if e.extended_code.get() == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            Err(eyre!("Flavor \"{name}\" already exists"))
        }

        Err(e) => Err(e.into()),
    }
}

pub fn edit_flavor(
    conn: &Connection,
    name: &str,
    new_name: Option<&str>,
    caffeine: Option<u32>,
    sugar: Option<u32>,
    calories: Option<u32>,
    color: Option<&str>,
) -> Result<()> {
    let result = conn.execute(
        "UPDATE flavors SET
             name     = COALESCE(?2, name),
             caffeine = COALESCE(?3, caffeine),
             sugar    = COALESCE(?4, sugar),
             calories = COALESCE(?5, calories),
             color    = COALESCE(?6, color)
         WHERE name = ?1",
        (name, new_name, caffeine, sugar, calories, color),
    );

    match result {
        Ok(0) => Err(eyre!("Flavor \"{name}\" not found in catalog")),
        Ok(_) => Ok(()),
        Err(rusqlite::Error::SqliteFailure(e, _))
            if e.extended_code.get() == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            // Only a rename can break the unique constraint
            let new_name = new_name.unwrap_or(name);
            Err(eyre!("Flavor \"{new_name}\" already exists"))
        }
        Err(e) => Err(e.into()),
    }
}

pub fn delete_flavor(conn: &Connection, name: &str) -> Result<()> {
    let result = conn.execute("DELETE FROM flavors WHERE name = ?1", [name]);

    match result {
        Ok(0) => Err(eyre!("Flavor \"{name}\" not found in catalog")),
        Ok(_) => Ok(()),
        Err(rusqlite::Error::SqliteFailure(e, _))
            if e.extended_code.get() == rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY =>
        {
            Err(eyre!(
                "Flavor \"{name}\" has logged cans and cannot be deleted"
            ))
        }
        Err(e) => Err(e.into()),
    }
}

pub fn list_entries(conn: &Connection, filter: &Filter) -> Result<Vec<Entry>> {
    let mut stmt = conn.prepare(
        "SELECT e.id, f.name AS flavor, e.price, e.drunk_at
         FROM entries e
         JOIN flavors f ON e.flavor_id = f.id
         WHERE (?1 IS NULL OR f.name = ?1)
           AND (?2 IS NULL OR substr(e.drunk_at, 1, 7) = ?2)
         ORDER BY e.drunk_at DESC",
    )?;
    let params = (filter.flavor.as_deref(), filter.month.as_deref());
    let rows = stmt.query_map(params, entry_from_row)?;

    let entries = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(entries)
}

/// Totals for the year of `today`, its caffeine and the current streak
pub fn summary(conn: &Connection, today: Date) -> Result<Summary> {
    let summary = conn.query_row(
        "SELECT
             COUNT(*) FILTER (WHERE substr(e.drunk_at, 1, 4) = substr(?1, 1, 4)) AS cans,
             COALESCE(SUM(e.price)
                 FILTER (WHERE substr(e.drunk_at, 1, 4) = substr(?1, 1, 4)), 0.0) AS spent,
             COALESCE(SUM(f.caffeine)
                 FILTER (WHERE substr(e.drunk_at, 1, 10) = ?1), 0) AS caffeine,
             CAST(julianday(?1) - julianday(MAX(substr(e.drunk_at, 1, 10))
                 FILTER (WHERE substr(e.drunk_at, 1, 10) <= ?1)) AS INTEGER) AS free_days
         FROM entries e
         JOIN flavors f ON e.flavor_id = f.id",
        [today.to_string()],
        |row| {
            Ok(Summary {
                cans_this_year: row.get("cans")?,
                spent_this_year: row.get("spent")?,
                caffeine_today: row.get("caffeine")?,
                free_days: row.get("free_days")?,
            })
        },
    )?;
    Ok(summary)
}

/// The latest `limit` cans, newest first
pub fn recent_cans(conn: &Connection, limit: u32) -> Result<Vec<RecentCan>> {
    let mut stmt = conn.prepare(
        "SELECT f.name AS flavor, f.color, e.price, e.drunk_at
         FROM entries e
         JOIN flavors f ON e.flavor_id = f.id
         ORDER BY e.drunk_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |row| {
        let text: String = row.get("drunk_at")?;
        let drunk_at = PrimitiveDateTime::parse(&text, DATETIME_FORMAT)
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(3, Type::Text, Box::new(e)))?;

        Ok(RecentCan {
            flavor: row.get("flavor")?,
            color: row.get("color")?,
            price: row.get("price")?,
            drunk_at,
        })
    })?;

    let cans = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(cans)
}

/// Number of cans for each day of `year` that has any
pub fn cans_per_day(conn: &Connection, year: i32) -> Result<HashMap<Date, u32>> {
    let mut stmt = conn.prepare(
        "SELECT substr(drunk_at, 1, 10), COUNT(*)
         FROM entries
         WHERE substr(drunk_at, 1, 4) = ?1
         GROUP BY 1",
    )?;
    let rows = stmt.query_map([year.to_string()], |row| {
        let text: String = row.get(0)?;
        let date = Date::parse(&text, DATE_FORMAT)
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(e)))?;
        Ok((date, row.get(1)?))
    })?;

    let days = rows.collect::<rusqlite::Result<HashMap<_, _>>>()?;
    Ok(days)
}

/// Months with logged cans as `YYYY-MM`, newest first
pub fn list_months(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt =
        conn.prepare("SELECT DISTINCT substr(drunk_at, 1, 7) FROM entries ORDER BY 1 DESC")?;
    let rows = stmt.query_map([], |row| row.get(0))?;

    let months = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(months)
}

pub fn edit_entry(
    conn: &Connection,
    id: i64,
    flavor_id: Option<i64>,
    price: Option<f64>,
    drunk_at: Option<PrimitiveDateTime>,
) -> Result<()> {
    let drunk_at = drunk_at.map(format_datetime).transpose()?;

    let updated = conn.execute(
        "UPDATE entries SET
             flavor_id = COALESCE(?2, flavor_id),
             price     = COALESCE(?3, price),
             drunk_at  = COALESCE(?4, drunk_at)
         WHERE id = ?1",
        (id, flavor_id, price, drunk_at),
    )?;

    if updated == 0 {
        Err(eyre!("Entry {id} not found"))
    } else {
        Ok(())
    }
}

pub fn delete_entry(conn: &Connection, id: i64) -> Result<()> {
    let deleted = conn.execute("DELETE FROM entries WHERE id = ?1", [id])?;

    if deleted == 0 {
        Err(eyre!("Entry {id} not found"))
    } else {
        Ok(())
    }
}
