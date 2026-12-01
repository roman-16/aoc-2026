use std::{env, fs, path::PathBuf, thread, time::Duration};

use anyhow::{Context, Result, anyhow, bail};
use ureq::{Agent, Body, http::Response};

use crate::{calendar::YEAR, store::Part};

pub const NO_SESSION: &str =
    "no valid AoC session - put the session cookie from adventofcode.com in .env as AOC_SESSION";

const SPACING: Duration = Duration::from_secs(1);
const TIMEOUT: Duration = Duration::from_secs(30);
const UNREACHABLE: &str = "couldn't reach adventofcode.com";
const USER_AGENT: &str = "github.com/roman-16/aoc-2026 by roman@lerchster.dev";

pub struct Client {
    agent: Agent,
    last_request: PathBuf,
    session: Option<String>,
}

impl Client {
    pub fn new(last_request: PathBuf) -> Self {
        let config = Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(TIMEOUT))
            .user_agent(USER_AGENT)
            .build();

        Self {
            agent: config.into(),
            last_request,
            session: env::var("AOC_SESSION")
                .ok()
                .map(|session| session.trim().to_owned())
                .filter(|session| !session.is_empty()),
        }
    }

    pub const fn has_session(&self) -> bool {
        self.session.is_some()
    }

    pub fn input(&self, day: u8) -> Result<String> {
        let cookie = self.cookie()?;
        let mut request = self.agent.get(url(&format!("day/{day}/input")));
        request = request.header("Cookie", cookie);
        self.space_out()?;
        let response = request.call().context(UNREACHABLE)?;
        match response.status().as_u16() {
            200 => read(response),
            400 => bail!(NO_SESSION),
            404 => bail!(locked(day)),
            status => bail!("AoC answered {status} for the day {day} input"),
        }
    }

    pub fn puzzle(&self, day: u8) -> Result<String> {
        let mut request = self.agent.get(url(&format!("day/{day}")));
        if let Ok(cookie) = self.cookie() {
            request = request.header("Cookie", cookie);
        }
        self.space_out()?;
        let response = request.call().context(UNREACHABLE)?;
        match response.status().as_u16() {
            200 => read(response),
            404 => bail!(locked(day)),
            status => bail!("AoC answered {status} for the day {day} puzzle"),
        }
    }

    pub fn submit(&self, day: u8, part: Part, answer: &str) -> Result<String> {
        let request = self
            .agent
            .post(url(&format!("day/{day}/answer")))
            .header("Cookie", self.cookie()?);
        self.space_out()?;
        let level = part.to_string();
        let response = request
            .send_form([("answer", answer), ("level", level.as_str())])
            .context(UNREACHABLE)?;
        match response.status().as_u16() {
            200 => read(response),
            400 => bail!(NO_SESSION),
            status => bail!("AoC answered {status} to the answer"),
        }
    }

    fn cookie(&self) -> Result<String> {
        self.session
            .as_ref()
            .map(|session| format!("session={session}"))
            .ok_or_else(|| anyhow!(NO_SESSION))
    }

    fn space_out(&self) -> Result<()> {
        if let Some(left) = fs::metadata(&self.last_request)
            .and_then(|stamp| stamp.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .and_then(|since| SPACING.checked_sub(since))
        {
            thread::sleep(left);
        }
        if let Some(folder) = self.last_request.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&self.last_request, "").context("couldn't write data/last-request")
    }
}

fn locked(day: u8) -> String {
    format!("AoC hasn't unlocked day {day} yet - check the PC's clock")
}

fn read(mut response: Response<Body>) -> Result<String> {
    response
        .body_mut()
        .read_to_string()
        .context("couldn't read AoC's answer")
}

fn url(path: &str) -> String {
    format!("https://adventofcode.com/{YEAR}/{path}")
}
