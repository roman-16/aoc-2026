use std::{process::ExitCode, time::Duration};

use anstyle::Style;
use anyhow::Result;
use solutions::days::{ALL, Day};

use crate::{
    Selection,
    client::Client,
    commands,
    solve::{Outcome, solve},
    store::{DayRecord, Part, Store},
    style::{self, BAD, DIM, GOOD, HEADING, STAR},
};

pub fn run(selection: Selection, client: &Client, store: &Store) -> Result<ExitCode> {
    let days: Vec<&Day> = match selection {
        Selection::All => ALL.iter().collect(),
        Selection::Day(number) => vec![commands::started(number)?],
    };
    if days.is_empty() {
        println!("No days yet. Run: just new 1");
        return Ok(ExitCode::SUCCESS);
    }

    let mut answers = store.answers()?;
    let mut rows = Vec::new();
    for day in days {
        let input = commands::input(day.number, client, store, &mut answers)?;
        let record = answers.day(day.number);
        rows.push(Row {
            cells: [
                cell(solve(day.part1, &input), &record, Part::One),
                day.part2.map_or_else(
                    || free(record.complete),
                    |part2| cell(solve(part2, &input), &record, Part::Two),
                ),
            ],
            day,
        });
    }

    if let [row] = rows.as_slice() {
        print_day(row);
    } else {
        print_table(&rows);
    }

    let failed = rows
        .iter()
        .flat_map(|row| &row.cells)
        .any(|cell| cell.failed);
    Ok(if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

struct Row<'day> {
    cells: [Cell; 2],
    day: &'day Day,
}

struct Cell {
    body: Body,
    failed: bool,
    mark: (char, Style),
}

enum Body {
    Answer { answer: String, elapsed: Duration },
    Note { style: Style, text: String },
}

#[derive(Clone, Copy, Default)]
struct Widths {
    answer: usize,
    time: usize,
}

impl Cell {
    fn render(&self, widths: Widths, last: bool) -> String {
        let (symbol, mark_style) = self.mark;
        let body = match &self.body {
            Body::Answer { answer, elapsed } => format!(
                "{answer:<answer_width$}  {DIM}{:>time_width$}{DIM:#}",
                style::duration(*elapsed),
                answer_width = widths.answer,
                time_width = widths.time
            ),
            Body::Note { style, text } if last => format!("{style}{text}{style:#}"),
            Body::Note { style, text } => format!(
                "{style}{text:<width$}{style:#}",
                width = widths.answer.saturating_add(2).saturating_add(widths.time)
            ),
        };
        format!("{mark_style}{symbol}{mark_style:#} {body}")
    }
}

impl Widths {
    fn of<'cell>(cells: impl IntoIterator<Item = &'cell Cell>) -> Self {
        let mut widths = Self::default();
        let mut note = 0;
        for cell in cells {
            match &cell.body {
                Body::Answer { answer, elapsed } => {
                    widths.answer = widths.answer.max(answer.chars().count());
                    widths.time = widths.time.max(style::duration(*elapsed).chars().count());
                }
                Body::Note { text, .. } => note = note.max(text.chars().count()),
            }
        }
        let room = widths.answer.saturating_add(2).saturating_add(widths.time);
        widths.answer = widths.answer.saturating_add(note.saturating_sub(room));
        widths
    }

    const fn cell(self) -> usize {
        self.answer.saturating_add(4).saturating_add(self.time)
    }
}

fn cell(outcome: Outcome, record: &DayRecord, part: Part) -> Cell {
    match outcome {
        Outcome::Solved { answer, elapsed } => {
            let accepted = record.part(part).accepted.as_deref();
            let (mark, shown) = match accepted {
                Some(accepted) if accepted == answer => (('✓', GOOD), answer),
                Some(accepted) => (('✗', BAD), format!("{answer} (accepted {accepted})")),
                None => (('·', DIM), answer),
            };
            Cell {
                body: Body::Answer {
                    answer: shown,
                    elapsed,
                },
                failed: mark.0 == '✗',
                mark,
            }
        }
        Outcome::Unsolved => Cell {
            body: Body::Note {
                style: DIM,
                text: "not solved yet".to_owned(),
            },
            failed: false,
            mark: ('-', DIM),
        },
        Outcome::Panicked(message) => Cell {
            body: Body::Note {
                style: BAD,
                text: format!("panicked: {message}"),
            },
            failed: true,
            mark: ('✗', BAD),
        },
    }
}

fn free(collected: bool) -> Cell {
    let (mark, text) = if collected {
        (('★', STAR), "free star")
    } else {
        (('·', DIM), "free once all other stars are in")
    };
    Cell {
        body: Body::Note {
            style: DIM,
            text: text.to_owned(),
        },
        failed: false,
        mark,
    }
}

fn print_day(row: &Row) {
    let widths = Widths::of(&row.cells);
    anstream::println!(
        "{HEADING}Day {}: {}{HEADING:#}",
        row.day.number,
        row.day.title
    );
    for (part, cell) in ["1", "2"].iter().zip(&row.cells) {
        anstream::println!("  Part {part}  {}", cell.render(widths, true));
    }
}

fn print_table(rows: &[Row]) {
    let title_width = rows
        .iter()
        .map(|row| row.day.title.chars().count())
        .max()
        .unwrap_or_default()
        .max("Puzzle".len());
    let first = Widths::of(rows.iter().filter_map(|row| row.cells.first()));
    let second = Widths::of(rows.iter().filter_map(|row| row.cells.last()));

    anstream::println!(
        "{DIM}Day  {:<title_width$}  {:<cell_width$}  Part 2{DIM:#}",
        "Puzzle",
        "Part 1",
        cell_width = first.cell()
    );
    for row in rows {
        let [part1, part2] = &row.cells;
        anstream::println!(
            "{:>3}  {:<title_width$}  {}  {}",
            row.day.number,
            row.day.title,
            part1.render(first, false),
            part2.render(second, true)
        );
    }

    let total = rows
        .iter()
        .flat_map(|row| &row.cells)
        .filter_map(|cell| match cell.body {
            Body::Answer { elapsed, .. } => Some(elapsed),
            Body::Note { .. } => None,
        })
        .fold(Duration::ZERO, Duration::saturating_add);
    anstream::println!("{DIM}Total {}{DIM:#}", style::duration(total));
}
