use clap::{ArgGroup, Parser, Subcommand};
use time::{PrimitiveDateTime, macros::format_description};

pub fn parse_datetime(s: &str) -> Result<PrimitiveDateTime, time::error::Parse> {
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
        #[arg(value_parser = parse_flavor_name)]
        flavor: String,
        #[arg(long, value_parser = parse_price)]
        price: f64,
        #[arg(long, value_parser = parse_datetime)]
        at: Option<PrimitiveDateTime>,
    },
    /// List logged cans
    List,
    /// Edit a logged can
    #[command(group(
        ArgGroup::new("changes")
            .required(true)
            .multiple(true)
            .args(["flavor", "price", "at"])
    ))]
    Edit {
        /// ID shown by `list`
        id: i64,
        #[arg(long, value_parser = parse_flavor_name)]
        flavor: Option<String>,
        #[arg(long, value_parser = parse_price)]
        price: Option<f64>,
        #[arg(long, value_parser = parse_datetime)]
        at: Option<PrimitiveDateTime>,
    },
    /// Delete a logged can
    Delete {
        /// ID shown by `list`
        id: i64,
    },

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
        #[arg(value_parser = parse_flavor_name)]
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
    /// Edit a flavor in the catalog
    #[command(group(
        ArgGroup::new("changes")
            .required(true)
            .multiple(true)
            .args(["new_name", "caffeine", "sugar", "calories", "color"])
    ))]
    Edit {
        #[arg(value_parser = parse_flavor_name)]
        name: String,
        /// Rename the flavor
        #[arg(long = "name", value_name = "NAME", value_parser = parse_flavor_name)]
        new_name: Option<String>,
        #[arg(long)]
        caffeine: Option<u32>,
        #[arg(long)]
        sugar: Option<u32>,
        #[arg(long)]
        calories: Option<u32>,
        #[arg(long, value_parser = parse_non_empty)]
        color: Option<String>,
    },
    /// Delete a flavor that has no logged cans
    Delete {
        #[arg(value_parser = parse_flavor_name)]
        name: String,
    },
}

fn parse_flavor_name(s: &str) -> Result<String, String> {
    let name = s
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase();

    if name.is_empty() {
        Err("Flavor name cannot be empty".to_string())
    } else {
        Ok(name)
    }
}

fn parse_non_empty(s: &str) -> Result<String, String> {
    let value = s.trim();

    if value.is_empty() {
        Err("Value cannot be empty".to_string())
    } else {
        Ok(value.to_string())
    }
}

pub fn parse_price(s: &str) -> Result<f64, String> {
    let price: f64 = s.parse().map_err(|_| "Invalid price format".to_string())?;

    if price.is_finite() && price >= 0.0 {
        Ok(price)
    } else {
        Err("Price must be zero or greater".to_string())
    }
}
