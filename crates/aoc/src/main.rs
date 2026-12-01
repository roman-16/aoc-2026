mod calendar;
mod client;
mod commands;
mod page;
mod solve;
mod store;
mod style;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::{
    calendar::{LAST_DAY, YEAR},
    client::Client,
    store::{Part, Store},
};

#[derive(Parser)]
#[command(about = "Solve Advent of Code 2026", disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Start a day: code file, input, puzzle link")]
    New {
        #[arg(default_value = "today", value_parser = parse_target)]
        day: Target,
    },
    #[command(about = "Read the puzzle in the terminal")]
    Read {
        #[arg(default_value = "today", value_parser = parse_target)]
        day: Target,
    },
    #[command(about = "Solve and compare with your accepted answers")]
    Run {
        #[arg(default_value = "all", value_parser = parse_selection)]
        day: Selection,
    },
    #[command(about = "Send an answer to AoC")]
    Submit {
        #[arg(value_parser = parse_day)]
        day: u8,
        #[arg(value_parser = parse_part)]
        part: Part,
    },
    #[command(about = "Benchmark; with all days, update the README table")]
    Time {
        #[arg(default_value = "all", value_parser = parse_selection)]
        day: Selection,
    },
}

#[derive(Clone, Copy)]
pub enum Target {
    Day(u8),
    Today,
}

#[derive(Clone, Copy)]
pub enum Selection {
    All,
    Day(u8),
}

fn main() -> ExitCode {
    let store = Store::new();
    let client = Client::new(store.last_request());
    let outcome = match Cli::parse().command {
        Command::New { day } => commands::new::new(day, &client, &store),
        Command::Read { day } => commands::read::read(day, &client, &store),
        Command::Run { day } => commands::run::run(day, &client, &store),
        Command::Submit { day, part } => commands::submit::submit(day, part, &client, &store),
        Command::Time { day } => commands::time::time(day, &client, &store),
    };

    outcome.unwrap_or_else(|error| {
        anstream::eprintln!(
            "{}error:{} {error:#}",
            style::BAD,
            style::BAD.render_reset()
        );
        ExitCode::FAILURE
    })
}

fn parse_day(text: &str) -> Result<u8, String> {
    text.parse()
        .ok()
        .filter(|day| (1..=LAST_DAY).contains(day))
        .ok_or_else(|| format!("AoC {YEAR} has days 1-{LAST_DAY}"))
}

fn parse_part(text: &str) -> Result<Part, String> {
    match text {
        "1" => Ok(Part::One),
        "2" => Ok(Part::Two),
        _ => Err("a part is 1 or 2".to_owned()),
    }
}

fn parse_selection(text: &str) -> Result<Selection, String> {
    if text == "all" {
        Ok(Selection::All)
    } else {
        parse_day(text).map(Selection::Day)
    }
}

fn parse_target(text: &str) -> Result<Target, String> {
    if text == "today" {
        Ok(Target::Today)
    } else {
        parse_day(text).map(Target::Day)
    }
}
