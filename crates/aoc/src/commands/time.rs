use std::{fs, process::ExitCode, time::Duration};

use anyhow::{Context, Result};
use solutions::days::{ALL, Day};

use crate::{
    Selection,
    calendar::YEAR,
    client::Client,
    commands,
    solve::{Outcome, median, solve},
    store::{Answers, Part, Store, root},
    style::{self, BAD, DIM},
};

const PROGRESS_END: &str = "<!-- /progress -->";
const PROGRESS_START: &str = "<!-- progress -->\n";
const WIDTH: usize = 8;

pub fn time(selection: Selection, client: &Client, store: &Store) -> Result<ExitCode> {
    let days: Vec<&Day> = match selection {
        Selection::All => ALL.iter().collect(),
        Selection::Day(number) => vec![commands::started(number)?],
    };
    if days.is_empty() {
        println!("No days yet. Run: just new 1");
        return Ok(ExitCode::SUCCESS);
    }

    let title_width = days
        .iter()
        .map(|day| day.title.chars().count())
        .max()
        .unwrap_or_default();
    let mut answers = store.answers()?;
    let mut rows = Vec::new();
    for day in days {
        let input = commands::input(day.number, client, store, &mut answers)?;
        let row = [
            Some(timing(day.part1, &input)),
            day.part2.map(|part2| timing(part2, &input)),
        ];
        let [part1, part2] = row.each_ref().map(|timing| cell(timing.as_ref()));
        anstream::println!(
            "{:>2}  {:<title_width$}  {part1}  {part2}",
            day.number,
            day.title,
        );
        rows.push((day, row));
    }

    if matches!(selection, Selection::Day(_)) {
        return Ok(ExitCode::SUCCESS);
    }
    let total = rows
        .iter()
        .flat_map(|(_, timings)| timings)
        .filter_map(|timing| match timing {
            Some(Timing::Measured(elapsed)) => Some(*elapsed),
            _ => None,
        })
        .fold(Duration::ZERO, Duration::saturating_add);
    write_readme(&progress(&rows, &answers, total))?;
    println!("Total {}. README.md updated.", style::duration(total));
    Ok(ExitCode::SUCCESS)
}

enum Timing {
    Measured(Duration),
    Panicked,
    Unsolved,
}

fn timing(part: fn(&str) -> String, input: &str) -> Timing {
    match solve(part, input) {
        Outcome::Solved { elapsed, .. } => Timing::Measured(median(part, input).unwrap_or(elapsed)),
        Outcome::Unsolved => Timing::Unsolved,
        Outcome::Panicked(_) => Timing::Panicked,
    }
}

fn cell(timing: Option<&Timing>) -> String {
    match timing {
        Some(Timing::Measured(elapsed)) => format!("{:>WIDTH$}", style::duration(*elapsed)),
        Some(Timing::Panicked) => format!("{BAD}{:>WIDTH$}{BAD:#}", "panicked"),
        Some(Timing::Unsolved) => format!("{DIM}{:>WIDTH$}{DIM:#}", "-"),
        None => format!("{DIM}{:>WIDTH$}{DIM:#}", "free"),
    }
}

fn progress(rows: &[(&Day, [Option<Timing>; 2])], answers: &Answers, total: Duration) -> String {
    let table = rows
        .iter()
        .map(|(day, timings)| {
            let record = answers.day(day.number);
            let [part1, part2] = [Part::One, Part::Two].map(|part| {
                let star = if record.star(part) { "★" } else { "☆" };
                match timings.get(usize::from(part == Part::Two)) {
                    Some(Some(Timing::Measured(elapsed))) => {
                        format!("{star} {}", style::duration(*elapsed))
                    }
                    _ => star.to_owned(),
                }
            });
            let title = day
                .title
                .replace('|', "\\|")
                .replace('[', "\\[")
                .replace(']', "\\]");
            format!(
                "| {number} | [{title}](https://adventofcode.com/{YEAR}/day/{number}) | {part1} | {part2} |\n",
                number = day.number
            )
        })
        .collect::<Vec<_>>()
        .concat();
    let machine = processor().map_or_else(String::new, |processor| format!(" on {processor}"));

    format!(
        "| Day | Puzzle | Part 1 | Part 2 |\n| --: | :-- | :-- | :-- |\n{table}\n**Total {}**{machine}.\n",
        style::duration(total)
    )
}

fn processor() -> Option<String> {
    fs::read_to_string("/proc/cpuinfo")
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("model name"))
        .and_then(|rest| rest.split_once(':'))
        .map(|(_, name)| name.trim().to_owned())
}

fn write_readme(progress: &str) -> Result<()> {
    let path = root().join("README.md");
    let readme = fs::read_to_string(&path).context("couldn't read README.md")?;
    let (head, rest) = readme
        .split_once(PROGRESS_START)
        .context("README.md has no <!-- progress --> marker")?;
    let (_, tail) = rest
        .split_once(PROGRESS_END)
        .context("README.md has no <!-- /progress --> marker")?;
    fs::write(
        &path,
        format!("{head}{PROGRESS_START}\n{progress}\n{PROGRESS_END}{tail}"),
    )
    .context("couldn't write README.md")
}
