use std::{fs, process::ExitCode};

use anyhow::{Context, Result};

use crate::{
    Target,
    calendar::{self, LAST_DAY, YEAR},
    client::Client,
    commands, page,
    store::{Store, root},
    style::HEADING,
};

const DAY_TEMPLATE: &str = include_str!("../../templates/day.rs");
const LAST_DAY_TEMPLATE: &str = include_str!("../../templates/last_day.rs");
const LIST_START: &str = "days! {";

pub fn new(target: Target, client: &Client, store: &Store) -> Result<ExitCode> {
    let day = commands::day_of(target, "new")?;
    calendar::wait_for_unlock(day)?;

    let mut answers = store.answers()?;
    let title = page::puzzle(&commands::puzzle_html(day, client, store, &mut answers)?)
        .title
        .context("couldn't find the puzzle's title on AoC's page")?;
    let code = format!("crates/solutions/src/days/day{day:02}.rs");
    let created = scaffold(day, &title, &code)?;

    anstream::println!("{HEADING}Day {day}: {title}{HEADING:#}");
    println!("  puzzle  https://adventofcode.com/{YEAR}/day/{day}");
    if created {
        println!("  code    {code}");
    } else {
        println!("  code    {code} (already started)");
    }

    if store.input(day)?.is_none() {
        store.save_input(day, &client.input(day)?)?;
    }
    println!("  input   {}", Store::input_path(day));
    Ok(ExitCode::SUCCESS)
}

fn scaffold(day: u8, title: &str, code: &str) -> Result<bool> {
    let path = root().join(code);
    let created = !path.exists();
    if created {
        let template = if day == LAST_DAY {
            LAST_DAY_TEMPLATE
        } else {
            DAY_TEMPLATE
        };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).context("couldn't create the days folder")?;
        }
        fs::write(&path, template.replace("__TITLE__", &format!("{title:?}")))
            .with_context(|| format!("couldn't write {code}"))?;
    }
    register(day)?;
    Ok(created)
}

fn register(day: u8) -> Result<()> {
    let path = root().join("crates/solutions/src/days.rs");
    let source = fs::read_to_string(&path).context("couldn't read days.rs")?;
    let (head, rest) = source
        .split_once(LIST_START)
        .context("days.rs has no days! list")?;

    let module = format!("day{day:02}");
    let rest = rest.strip_prefix('\n').unwrap_or(rest);
    let mut entries: Vec<String> = rest
        .lines()
        .take_while(|line| *line != "}")
        .filter(|line| !line.contains(&format!(" {module} ")))
        .map(str::to_owned)
        .collect();
    let parts = if day == LAST_DAY {
        "part1"
    } else {
        "part1, part2"
    };
    entries.push(format!("    {day} => {module} {{ {parts} }},"));
    entries.sort_by_key(|entry| {
        entry
            .split_whitespace()
            .next()
            .and_then(|number| number.parse::<u8>().ok())
    });

    let tail: Vec<&str> = rest
        .lines()
        .skip_while(|line| *line != "}")
        .skip(1)
        .collect();
    let mut updated = format!("{head}{LIST_START}\n{}\n}}\n", entries.join("\n"));
    if !tail.is_empty() {
        updated.push_str(&tail.join("\n"));
        updated.push('\n');
    }
    fs::write(&path, updated).context("couldn't write days.rs")
}
