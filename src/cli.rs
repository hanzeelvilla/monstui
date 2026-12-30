use clap::{Parser, Subcommand};
use time::{PrimitiveDateTime, macros::format_description};

fn parse_datetime(s: &str) -> Result<PrimitiveDateTime, time::error::Parse> {
    let format = format_description!("[year]-[month]-[day] [hour]:[minute]");
    PrimitiveDateTime::parse(s, &format)
}

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Log a can
    Add {
        flavor: String,
        #[arg(long)]
        price: f64,
        #[arg(long, value_parser = parse_datetime)]
        at: Option<PrimitiveDateTime>,
    },
    /// List logged cans
    List,

    /// Manage the flavor catalog
    Flavor {
        #[command(subcommand)]
        command: FlavorCommand,
    },
}

#[derive(Subcommand)]
pub enum FlavorCommand {
    /// Add a new flavor to the catalog
    Add {
        #[arg(value_parser = parse_non_empty)]
        name: String,
        #[arg(long)]
        caffeine: u32,
        #[arg(long)]
        sugar: u32,
        #[arg(long)]
        calories: u32,
        #[arg(long, value_parser = parse_non_empty)]
        color: String,
    },
    /// List all flavors in the catalog
    List,
}

fn parse_non_empty(s: &str) -> Result<String, String> {
    let value = s.trim();

    if value.is_empty() {
        Err("Value cannot be empty".to_string())
    } else {
        Ok(value.to_string())
    }
}
