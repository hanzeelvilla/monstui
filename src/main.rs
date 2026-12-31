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
        Some(Command::List) => println!("Listing cans"),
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
        },
        None => println!("No command provided"),
    }
    Ok(())
}
