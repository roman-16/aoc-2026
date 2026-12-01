use std::{
    hint::black_box,
    panic,
    time::{Duration, Instant},
};

const BUDGET: Duration = Duration::from_secs(1);
const MAX_SAMPLES: usize = 65_536;

pub enum Outcome {
    Panicked(String),
    Solved { answer: String, elapsed: Duration },
    Unsolved,
}

pub fn solve(part: fn(&str) -> String, input: &str) -> Outcome {
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let start = Instant::now();
    let result = panic::catch_unwind(|| part(black_box(input)));
    let elapsed = start.elapsed();
    panic::set_hook(hook);

    match result {
        Ok(answer) => Outcome::Solved { answer, elapsed },
        Err(payload) => {
            let message = payload
                .downcast_ref::<&str>()
                .map(ToString::to_string)
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            if message.starts_with("not yet implemented") {
                Outcome::Unsolved
            } else {
                Outcome::Panicked(message)
            }
        }
    }
}

pub fn median(part: fn(&str) -> String, input: &str) -> Option<Duration> {
    let mut samples = Vec::new();
    let mut spent = Duration::ZERO;
    while spent < BUDGET && samples.len() < MAX_SAMPLES {
        let start = Instant::now();
        black_box(part(black_box(input)));
        let elapsed = start.elapsed();
        spent = spent.saturating_add(elapsed);
        samples.push(elapsed);
    }
    samples.sort_unstable();
    samples.get(samples.len() / 2).copied()
}
