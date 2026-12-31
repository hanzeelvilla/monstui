use std::fs;

use color_eyre::{
    Result,
    eyre::{OptionExt, eyre},
};
use directories::ProjectDirs;
use rusqlite::{Connection, OptionalExtension, Row};
use time::{PrimitiveDateTime, macros::format_description};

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

pub fn format_datetime(datetime: PrimitiveDateTime) -> Result<String> {
    let format = format_description!("[year]-[month]-[day] [hour]:[minute]");
    Ok(datetime.format(&format)?)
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
