pub struct Day {
    pub number: u8,
    pub part1: fn(&str) -> String,
    pub part2: Option<fn(&str) -> String>,
    pub title: &'static str,
}

macro_rules! days {
    (@part2 $module:ident) => {
        None
    };
    (@part2 $module:ident $part2:ident) => {
        Some(|input| $module::$part2(input).to_string())
    };
    ($($number:literal => $module:ident { part1 $(, $part2:ident)? }),* $(,)?) => {
        $(pub mod $module;)*

        pub const ALL: &[Day] = &[$(Day {
            number: $number,
            part1: |input| $module::part1(input).to_string(),
            part2: days!(@part2 $module $($part2)?),
            title: $module::TITLE,
        }),*];
    };
}

days! {
    1 => day01 { part1, part2 },
    2 => day02 { part1, part2 },
    3 => day03 { part1, part2 },
    4 => day04 { part1, part2 },
    5 => day05 { part1, part2 },
    6 => day06 { part1, part2 },
    7 => day07 { part1, part2 },
    8 => day08 { part1, part2 },
    9 => day09 { part1, part2 },
    10 => day10 { part1, part2 },
    11 => day11 { part1, part2 },
    12 => day12 { part1 },
}

pub fn find(number: u8) -> Option<&'static Day> {
    ALL.iter().find(|day| day.number == number)
}
