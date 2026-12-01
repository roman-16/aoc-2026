pub mod new;
pub mod read;
pub mod run;
pub mod submit;
pub mod time;

use anyhow::{Context, Result, anyhow};
use jiff::Timestamp;
use solutions::days::{self, Day};

use crate::{
    Target, calendar,
    client::{Client, NO_SESSION},
    page::{self, Puzzle},
    store::{Answers, Store},
    style,
};

pub fn day_of(target: Target, command: &str) -> Result<u8> {
    match target {
        Target::Day(day) => Ok(day),
        Target::Today => calendar::today(command),
    }
}

pub fn started(number: u8) -> Result<&'static Day> {
    days::find(number).ok_or_else(|| anyhow!("day {number} isn't started. Run: just new {number}"))
}

pub fn input(day: u8, client: &Client, store: &Store, answers: &mut Answers) -> Result<String> {
    if client.has_session() && answers.day(day).stale(Timestamp::now()) {
        match refresh(day, client, store, answers) {
            Ok(puzzle) if !puzzle.signed_in => warn(day, NO_SESSION),
            Ok(_) => {}
            Err(error) => warn(day, &format!("{error:#}")),
        }
    }

    if let Some(input) = store.input(day)? {
        return Ok(input);
    }
    let input = client.input(day)?;
    store.save_input(day, &input)?;
    Ok(input)
}

pub fn puzzle_html(
    day: u8,
    client: &Client,
    store: &Store,
    answers: &mut Answers,
) -> Result<String> {
    if let Some(html) = store.puzzle(day)?
        && (!client.has_session() || !answers.day(day).stale(Timestamp::now()))
    {
        return Ok(html);
    }
    refresh(day, client, store, answers)?;
    store
        .puzzle(day)?
        .context("couldn't keep the puzzle page in data/puzzles")
}

pub fn refresh(day: u8, client: &Client, store: &Store, answers: &mut Answers) -> Result<Puzzle> {
    let puzzle = page::puzzle(&client.puzzle(day)?);
    if puzzle.signed_in || store.puzzle(day)?.is_none() {
        store.save_puzzle(day, &puzzle.articles)?;
    }
    answers.day_mut(day).learn(&puzzle, Timestamp::now());
    store.save_answers(answers)?;
    Ok(puzzle)
}

fn warn(day: u8, message: &str) {
    anstream::eprintln!(
        "{}warning:{} couldn't check day {day} on AoC: {message}",
        style::WARNING,
        style::WARNING.render_reset()
    );
}
