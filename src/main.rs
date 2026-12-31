mod cli;
mod db;

use clap::Parser;
use cli::{Cli, Command, FlavorCommand};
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
            println!("Added {} can at {} for ${}", flavor, drunk_at, price);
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
                        "{:<30} {:>8} {:>8} {:>8} {:>8}",
                        "NAME", "CAFFEINE", "SUGAR", "CALORIES", "COLOR"
                    );

                    for flavor in flavors {
                        println!(
                            "{:<30} {:>8} {:>8} {:>8} {:>8}",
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
