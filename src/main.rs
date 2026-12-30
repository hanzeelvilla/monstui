mod cli;

use clap::Parser;
use cli::{Cli, Command, FlavorCommand};
use time::PrimitiveDateTime;

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
        Some(Command::List) => print!("Listing cans"),
        Some(Command::Flavor { command }) => match command {
            FlavorCommand::Add { name, caffeine, sugar, calories, color } => {
                print!("Added flavor {} with caffeine {}, sugar {}, calories {}, color {}", name, caffeine, sugar, calories, color)
            },
            FlavorCommand::List => print!("Listing flavors"),
        },
        None => print!("No command provided"),
    }
    Ok(())
}
