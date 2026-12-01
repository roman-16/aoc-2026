use std::{
    io::{IsTerminal, stderr},
    thread,
    time::Duration,
};

use anyhow::{Context, Result};
use jiff::{
    SignedDuration, Timestamp,
    civil::Date,
    tz::{self, TimeZone},
};

use crate::style;

pub const LAST_DAY: u8 = 12;
pub const YEAR: i16 = 2026;

const AOC_ZONE: TimeZone = TimeZone::fixed(tz::offset(-5));
const CLOCK_MARGIN: SignedDuration = SignedDuration::from_secs(2);
const TICK: Duration = Duration::from_secs(1);

pub fn today(command: &str) -> Result<u8> {
    let now = Timestamp::now();
    [TimeZone::system(), AOC_ZONE]
        .into_iter()
        .map(|zone| now.to_zoned_datetime(zone).date())
        .find_map(|date| {
            let day = u8::try_from(date.day()).ok()?;
            (date.year() == YEAR && date.month() == 12 && (1..=LAST_DAY).contains(&day))
                .then_some(day)
        })
        .with_context(|| format!("no puzzle today - name a day: just {command} 3"))
}

pub fn wait_for_unlock(day: u8) -> Result<()> {
    let unlock = Date::new(YEAR, 12, i8::try_from(day)?)?
        .to_zoned_datetime(AOC_ZONE)?
        .timestamp();
    let ready = unlock.checked_add(CLOCK_MARGIN)?;
    let at = unlock
        .to_zoned_datetime(TimeZone::system())
        .strftime("%H:%M")
        .to_string();
    let terminal = stderr().is_terminal();
    let mut waited = false;

    loop {
        let left = Timestamp::now().duration_until(ready);
        if left <= SignedDuration::ZERO {
            break;
        }
        let left = Duration::try_from(left)?;
        if terminal {
            anstream::eprint!(
                "\r{}Day {day} unlocks at {at} - waiting {}{}\x1b[K",
                style::DIM,
                style::countdown(left),
                style::DIM.render_reset()
            );
        } else if !waited {
            eprintln!(
                "Day {day} unlocks at {at} - waiting {}",
                style::countdown(left)
            );
        }
        waited = true;
        thread::sleep(left.min(TICK));
    }

    if waited && terminal {
        eprint!("\r\x1b[K");
    }
    Ok(())
}
