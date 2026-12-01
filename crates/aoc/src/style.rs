use std::time::Duration;

use anstyle::{AnsiColor, Style};

pub const BAD: Style = AnsiColor::Red.on_default();
pub const DIM: Style = Style::new().dimmed();
pub const GOOD: Style = AnsiColor::Green.on_default();
pub const HEADING: Style = Style::new().bold();
pub const STAR: Style = AnsiColor::Yellow.on_default();
pub const WARNING: Style = AnsiColor::Yellow.on_default();

pub fn countdown(left: Duration) -> String {
    let seconds = left
        .as_secs()
        .saturating_add(u64::from(left.subsec_nanos() > 0));
    let (hours, minutes, seconds) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    match (hours, minutes) {
        (0, 0) => format!("{seconds}s"),
        (0, _) => format!("{minutes}m {seconds}s"),
        _ => format!("{hours}h {minutes}m"),
    }
}

pub fn duration(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs_f64();
    let (value, unit) = if seconds < 1e-6 {
        (seconds * 1e9, "ns")
    } else if seconds < 1e-3 {
        (seconds * 1e6, "µs")
    } else if seconds < 1.0 {
        (seconds * 1e3, "ms")
    } else {
        (seconds, "s")
    };
    if value < 9.95 {
        format!("{value:.1} {unit}")
    } else {
        format!("{value:.0} {unit}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations() {
        assert_eq!(duration(Duration::from_nanos(800)), "800 ns");
        assert_eq!(duration(Duration::from_micros(112)), "112 µs");
        assert_eq!(duration(Duration::from_micros(1_234)), "1.2 ms");
        assert_eq!(duration(Duration::from_millis(2_500)), "2.5 s");
    }

    #[test]
    fn formats_countdowns() {
        assert_eq!(countdown(Duration::from_millis(40_500)), "41s");
        assert_eq!(countdown(Duration::from_secs(161)), "2m 41s");
        assert_eq!(countdown(Duration::from_mins(123)), "2h 3m");
    }
}
