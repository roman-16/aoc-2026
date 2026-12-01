use std::{
    collections::BTreeMap,
    fmt, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::page::Puzzle;

const RECHECK_AFTER: SignedDuration = SignedDuration::from_mins(15);

pub fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

pub struct Store {
    data: PathBuf,
}

impl Store {
    pub fn new() -> Self {
        Self {
            data: root().join("data"),
        }
    }

    pub fn answers(&self) -> Result<Answers> {
        read_optional(&self.data.join("answers.toml"))?.map_or_else(
            || Ok(Answers::default()),
            |text| toml::from_str(&text).context("couldn't read data/answers.toml"),
        )
    }

    pub fn input(&self, day: u8) -> Result<Option<String>> {
        read_optional(&self.data.join(format!("inputs/{day:02}.txt")))
    }

    pub fn last_request(&self) -> PathBuf {
        self.data.join("last-request")
    }

    pub fn input_path(day: u8) -> String {
        format!("data/inputs/{day:02}.txt")
    }

    pub fn puzzle(&self, day: u8) -> Result<Option<String>> {
        read_optional(&self.data.join(format!("puzzles/{day:02}.html")))
    }

    pub fn save_answers(&self, answers: &Answers) -> Result<()> {
        write(&self.data.join("answers.toml"), &toml::to_string(answers)?)
    }

    pub fn save_input(&self, day: u8, input: &str) -> Result<()> {
        write(&self.data.join(format!("inputs/{day:02}.txt")), input)
    }

    pub fn save_puzzle(&self, day: u8, html: &str) -> Result<()> {
        write(&self.data.join(format!("puzzles/{day:02}.html")), html)
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct Answers(BTreeMap<String, DayRecord>);

impl Answers {
    pub fn day(&self, day: u8) -> DayRecord {
        self.0.get(&key(day)).cloned().unwrap_or_default()
    }

    pub fn day_mut(&mut self, day: u8) -> &mut DayRecord {
        self.0.entry(key(day)).or_default()
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct DayRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<Timestamp>,
    #[serde(default)]
    pub complete: bool,
    #[serde(default, skip_serializing_if = "PartRecord::is_empty")]
    pub part1: PartRecord,
    #[serde(default, skip_serializing_if = "PartRecord::is_empty")]
    pub part2: PartRecord,
}

impl DayRecord {
    pub fn learn(&mut self, puzzle: &Puzzle, now: Timestamp) {
        self.checked = Some(now);
        for (part, answer) in [Part::One, Part::Two].into_iter().zip(&puzzle.answers) {
            self.part_mut(part).accepted = Some(answer.clone());
        }
        self.complete |= puzzle.complete;
    }

    pub const fn part(&self, part: Part) -> &PartRecord {
        match part {
            Part::One => &self.part1,
            Part::Two => &self.part2,
        }
    }

    pub const fn part_mut(&mut self, part: Part) -> &mut PartRecord {
        match part {
            Part::One => &mut self.part1,
            Part::Two => &mut self.part2,
        }
    }

    pub const fn star(&self, part: Part) -> bool {
        match part {
            Part::One => self.part1.accepted.is_some(),
            Part::Two => self.complete,
        }
    }

    pub fn stale(&self, now: Timestamp) -> bool {
        !self.complete
            && self
                .checked
                .is_none_or(|checked| now.duration_since(checked) >= RECHECK_AFTER)
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct PartRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub too_high: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub too_low: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wrong: Vec<String>,
}

impl PartRecord {
    const fn is_empty(&self) -> bool {
        self.accepted.is_none()
            && self.too_high.is_empty()
            && self.too_low.is_empty()
            && self.wrong.is_empty()
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Part {
    One,
    Two,
}

impl fmt::Display for Part {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::One => formatter.write_str("1"),
            Self::Two => formatter.write_str("2"),
        }
    }
}

fn key(day: u8) -> String {
    format!("day{day:02}")
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("couldn't read {}", path.display())),
    }
}

fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)
            .with_context(|| format!("couldn't create {}", folder.display()))?;
    }
    fs::write(path, text).with_context(|| format!("couldn't write {}", path.display()))
}
