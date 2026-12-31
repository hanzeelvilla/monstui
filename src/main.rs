mod cli;
mod db;

use clap::Parser;
use cli::{Cli, Command, FlavorCommand};
use color_eyre::eyre::eyre;
use time::PrimitiveDateTime;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let conn = db::open()?;

    match Cli::parse().command {
        Some(Command::Add { flavor, price, at }) => {
            let drunk_at = match at {
                Some(at) => at,
                None => {
                    let now = time::OffsetDateTime::now_local()?;
                    PrimitiveDateTime::new(now.date(), now.time())
                }
            };

            let flavor = db::find_flavor_by_name(&conn, &flavor)?
                .ok_or_else(|| eyre!("Flavor '{}' not found in catalog", flavor))?;
            db::add_entry(&conn, flavor.id, price, drunk_at)?;

            println!(
                "Logged a {} can for ${:.2} at {}",
                flavor.name,
                price,
                db::format_datetime(drunk_at)?
            );
        }
        Some(Command::List) => {
            let entries = db::list_entries(&conn)?;

            if entries.is_empty() {
                println!("No entries found");
            } else {
                println!(
                    "{:>4}  {:<30}  {:>8}  {:<16}",
                    "ID", "FLAVOR", "PRICE", "DRUNK AT"
                );

                for entry in entries {
                    println!(
                        "{:>4}  {:<30}  ${:>7.2}  {:<16}",
                        entry.id,
                        entry.flavor,
                        entry.price,
                        db::format_datetime(entry.drunk_at)?
                    );
                }
            }
        }
        Some(Command::Edit {
            id,
            flavor,
            price,
            at,
        }) => {
            let flavor_id = match flavor {
                Some(name) => {
                    let flavor = db::find_flavor_by_name(&conn, &name)?
                        .ok_or_else(|| eyre!("Flavor '{}' not found in catalog", name))?;
                    Some(flavor.id)
                }
                None => None,
            };

            db::edit_entry(&conn, id, flavor_id, price, at)?;
            println!("Updated entry {id}");
        }
        Some(Command::Delete { id }) => {
            db::delete_entry(&conn, id)?;
            println!("Deleted entry {id}");
        }
        Some(Command::Flavor { command }) => match command {
            FlavorCommand::Add {
                name,
                caffeine,
                sugar,
                calories,
                color,
            } => {
                db::add_flavor(&conn, &name, caffeine, sugar, calories, &color)?;
                println!("Added flavor {name}");
            }
            FlavorCommand::List => {
                let flavors = db::list_flavors(&conn)?;

                if flavors.is_empty() {
                    println!("No flavors found");
                } else {
                    println!(
                        "{:>4}  {:<30}  {:>8}  {:>5}  {:>8}  {:<10}",
                        "ID", "NAME", "CAFFEINE", "SUGAR", "CALORIES", "COLOR"
                    );

                    for flavor in flavors {
                        println!(
                            "{:>4}  {:<30}  {:>8}  {:>5}  {:>8}  {:<10}",
                            flavor.id,
                            flavor.name,
                            flavor.caffeine,
                            flavor.sugar,
                            flavor.calories,
                            flavor.color
                        );
                    }
                }
            }
            FlavorCommand::Edit {
                name,
                new_name,
                caffeine,
                sugar,
                calories,
                color,
            } => {
                db::edit_flavor(
                    &conn,
                    &name,
                    new_name.as_deref(),
                    caffeine,
                    sugar,
                    calories,
                    color.as_deref(),
                )?;
                println!("Updated flavor {}", new_name.unwrap_or(name));
            }
            FlavorCommand::Delete { name } => {
                db::delete_flavor(&conn, &name)?;
                println!("Deleted flavor {name}");
            }
        },
        None => println!("No command provided"),
    }
    Ok(())
}
