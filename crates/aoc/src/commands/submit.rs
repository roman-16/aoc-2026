use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::{
    client::{Client, NO_SESSION},
    commands,
    page::{self, Hint, Verdict},
    solve::{Outcome, solve},
    store::{DayRecord, Part, PartRecord, Store},
    style::{BAD, GOOD, STAR},
};

const FREE_STAR_CLAIM: &str = "done";

pub fn submit(day: u8, part: Part, client: &Client, store: &Store) -> Result<ExitCode> {
    let solution = commands::started(day)?;
    if !client.has_session() {
        bail!(NO_SESSION);
    }
    let Some(solve_part) = (match part {
        Part::One => Some(solution.part1),
        Part::Two => solution.part2,
    }) else {
        return collect_free_star(day, client, store);
    };

    let mut answers = store.answers()?;
    let input = commands::input(day, client, store, &mut answers)?;
    let record = answers.day(day);
    if part == Part::Two && !record.star(Part::One) {
        bail!("solve part 1 first - nothing sent");
    }

    let answer = match solve(solve_part, &input) {
        Outcome::Solved { answer, .. } => answer,
        Outcome::Unsolved => bail!("part {part} isn't solved yet - nothing sent"),
        Outcome::Panicked(message) => bail!("part {part} panicked: {message} - nothing sent"),
    };
    println!("Day {day} part {part}: {answer}");

    if let Some(accepted) = &record.part(part).accepted {
        return Ok(if *accepted == answer {
            anstream::println!("{GOOD}✓{GOOD:#} Already accepted - nothing sent.");
            ExitCode::SUCCESS
        } else {
            anstream::println!("{BAD}✗{BAD:#} AoC already accepted {accepted} - nothing sent.");
            ExitCode::FAILURE
        });
    }
    if let Some(reason) = known_wrong(record.part(part), &answer) {
        anstream::println!("{BAD}✗{BAD:#} {reason}");
        return Ok(ExitCode::FAILURE);
    }

    let verdict = page::verdict(&client.submit(day, part, &answer)?);
    let record = answers.day_mut(day);
    let outcome = match verdict {
        Verdict::Right => {
            record.part_mut(part).accepted = Some(answer);
            record.checked = None;
            record.complete |= part == Part::Two;
            let stars = stars(record);
            anstream::println!("{STAR}★{STAR:#} Right answer. Day {day}: {STAR}{stars}{STAR:#}");
            ExitCode::SUCCESS
        }
        Verdict::Wrong { hint, wait } => {
            let rejected = record.part_mut(part);
            let summary = match hint {
                Hint::TooHigh => {
                    rejected.too_high.push(answer);
                    "Too high."
                }
                Hint::TooLow => {
                    rejected.too_low.push(answer);
                    "Too low."
                }
                Hint::None => {
                    rejected.wrong.push(answer);
                    "Not the right answer."
                }
            };
            anstream::println!("{BAD}✗{BAD:#} {summary}{}", next_try(wait));
            ExitCode::FAILURE
        }
        Verdict::TooSoon { wait } => {
            anstream::println!(
                "{BAD}✗{BAD:#} Sent too soon after the last answer.{}",
                next_try(wait)
            );
            ExitCode::FAILURE
        }
        Verdict::AlreadySolved => {
            commands::refresh(day, client, store, &mut answers)?;
            return Ok(match answers.day(day).part(part).accepted.clone() {
                Some(accepted) if accepted == answer => {
                    anstream::println!("{GOOD}✓{GOOD:#} AoC had already accepted this answer.");
                    ExitCode::SUCCESS
                }
                Some(accepted) => {
                    anstream::println!("{BAD}✗{BAD:#} AoC had already accepted {accepted}.");
                    ExitCode::FAILURE
                }
                None => {
                    anstream::println!(
                        "{BAD}✗{BAD:#} AoC says this part is already solved, but its page doesn't show the answer."
                    );
                    ExitCode::FAILURE
                }
            });
        }
        Verdict::SignedOut => bail!(NO_SESSION),
        Verdict::Unknown(text) => bail!("AoC replied: {text}"),
    };
    store.save_answers(&answers)?;
    Ok(outcome)
}

fn collect_free_star(day: u8, client: &Client, store: &Store) -> Result<ExitCode> {
    let mut answers = store.answers()?;
    let record = answers.day(day);
    if !record.star(Part::One) {
        bail!("solve part 1 first - nothing sent");
    }
    if record.complete {
        anstream::println!("{GOOD}✓{GOOD:#} Already collected - nothing sent.");
        return Ok(ExitCode::SUCCESS);
    }

    let outcome = match page::verdict(&client.submit(day, Part::Two, FREE_STAR_CLAIM)?) {
        Verdict::Right => {
            let record = answers.day_mut(day);
            record.complete = true;
            let stars = stars(record);
            anstream::println!(
                "{STAR}★{STAR:#} Free star collected. Day {day}: {STAR}{stars}{STAR:#}"
            );
            ExitCode::SUCCESS
        }
        Verdict::TooSoon { wait } => {
            anstream::println!(
                "{BAD}✗{BAD:#} Sent too soon after the last answer.{}",
                next_try(wait)
            );
            ExitCode::FAILURE
        }
        Verdict::AlreadySolved => {
            commands::refresh(day, client, store, &mut answers)?;
            return Ok(if answers.day(day).complete {
                anstream::println!("{GOOD}✓{GOOD:#} AoC had already given the free star.");
                ExitCode::SUCCESS
            } else {
                anstream::println!(
                    "{BAD}✗{BAD:#} AoC says this part is already solved, but its page doesn't show the free star."
                );
                ExitCode::FAILURE
            });
        }
        Verdict::Wrong { .. } => bail!("AoC didn't accept the free-star claim"),
        Verdict::SignedOut => bail!(NO_SESSION),
        Verdict::Unknown(text) => bail!("AoC replied: {text}"),
    };
    store.save_answers(&answers)?;
    Ok(outcome)
}

fn known_wrong(rejected: &PartRecord, answer: &str) -> Option<String> {
    if rejected.too_high.iter().any(|high| high == answer) {
        return Some("Already rejected as too high - not sent.".to_owned());
    }
    if rejected.too_low.iter().any(|low| low == answer) {
        return Some("Already rejected as too low - not sent.".to_owned());
    }
    if rejected.wrong.iter().any(|wrong| wrong == answer) {
        return Some("Already rejected - not sent.".to_owned());
    }

    let value: i128 = answer.parse().ok()?;
    let numbers = |answers: &[String]| -> Vec<i128> {
        answers
            .iter()
            .filter_map(|answer| answer.parse().ok())
            .collect()
    };
    if let Some(high) = numbers(&rejected.too_high)
        .into_iter()
        .filter(|high| value > *high)
        .min()
    {
        return Some(format!(
            "Not sent - above {high}, which AoC already called too high."
        ));
    }
    numbers(&rejected.too_low)
        .into_iter()
        .filter(|low| value < *low)
        .max()
        .map(|low| format!("Not sent - below {low}, which AoC already called too low."))
}

fn next_try(wait: Option<String>) -> String {
    wait.map_or_else(String::new, |wait| format!(" Next try in {wait}."))
}

fn stars(record: &DayRecord) -> String {
    [Part::One, Part::Two]
        .map(|part| if record.star(part) { '★' } else { '☆' })
        .iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rejected() -> PartRecord {
        PartRecord {
            too_high: vec!["4312".to_owned()],
            too_low: vec!["100".to_owned()],
            wrong: vec!["ABC".to_owned()],
            ..PartRecord::default()
        }
    }

    #[test]
    fn holds_back_answers_aoc_already_ruled_out() {
        let rejected = rejected();

        assert!(known_wrong(&rejected, "4312").is_some_and(|reason| reason.contains("too high")));
        assert!(known_wrong(&rejected, "4500").is_some_and(|reason| reason.contains("above 4312")));
        assert!(known_wrong(&rejected, "99").is_some_and(|reason| reason.contains("below 100")));
        assert!(known_wrong(&rejected, "ABC").is_some());
    }

    #[test]
    fn sends_answers_inside_the_bounds() {
        assert_eq!(known_wrong(&rejected(), "4127"), None);
        assert_eq!(known_wrong(&rejected(), "XYZ"), None);
    }
}
