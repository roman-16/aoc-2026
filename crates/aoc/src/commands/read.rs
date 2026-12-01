use std::process::ExitCode;

use anyhow::Result;
use terminal_size::{Width, terminal_size};

use crate::{Target, calendar, client::Client, commands, store::Store};

const DEFAULT_WIDTH: usize = 80;
const MAX_WIDTH: usize = 100;

pub fn read(target: Target, client: &Client, store: &Store) -> Result<ExitCode> {
    let day = commands::day_of(target, "read")?;
    calendar::wait_for_unlock(day)?;

    let mut answers = store.answers()?;
    let html = commands::puzzle_html(day, client, store, &mut answers)?;

    let width = terminal_size().map_or(DEFAULT_WIDTH, |(Width(width), _)| {
        usize::from(width).min(MAX_WIDTH)
    });
    print!("{}", html2text::from_read(html.as_bytes(), width)?);
    Ok(ExitCode::SUCCESS)
}
