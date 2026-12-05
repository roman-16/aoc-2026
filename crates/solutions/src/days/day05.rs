use std::{collections::HashSet, iter};

pub const TITLE: &str = "Rhythmic Factory";

const LARGEST_DISPLAY: u64 = 9999;

pub fn part1(input: &str) -> u64 {
    reachable(&buttons(input)).take(4).flatten().sum()
}

pub fn part2(input: &str) -> u64 {
    reachable(&buttons(input)).flatten().sum()
}

enum Button {
    Append(String),
    Backspace,
    Divide(u64),
    Multiply(u64),
    Octal,
    Replace(String, String),
}

impl Button {
    fn parse(label: &str) -> Self {
        let number = |text: &str| text.parse().expect("a button number");
        match (label, label.split_at(1), label.split_once("->")) {
            ("bksp", ..) => Self::Backspace,
            ("oct", ..) => Self::Octal,
            (_, _, Some((from, to))) => Self::Replace(from.to_owned(), to.to_owned()),
            (_, ("*", factor), _) => Self::Multiply(number(factor)),
            (_, ("/", divisor), _) => Self::Divide(number(divisor)),
            (digits, ..) => Self::Append(digits.to_owned()),
        }
    }

    fn press(&self, display: u64) -> u64 {
        Some(self.result(display))
            .filter(|&result| result <= LARGEST_DISPLAY)
            .unwrap_or(display)
    }

    fn result(&self, display: u64) -> u64 {
        let digits = match self {
            Self::Append(digits) if display == 0 => digits.clone(),
            Self::Append(digits) => format!("{display}{digits}"),
            Self::Backspace => return display / 10,
            Self::Divide(divisor) => return display / divisor,
            Self::Multiply(factor) => return display * factor,
            Self::Octal => format!("{display:o}"),
            Self::Replace(from, to) => display.to_string().replace(from, to),
        };
        digits.parse().expect("the display shows a number")
    }
}

fn buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|button| {
            let label = button
                .strip_prefix('[')
                .and_then(|button| button.strip_suffix(']'))
                .expect("a button in brackets");
            Button::parse(label)
        })
        .collect()
}

fn reachable(buttons: &[Button]) -> impl Iterator<Item = Vec<u64>> {
    let mut reached = HashSet::from([0]);
    iter::successors(Some(vec![0]), move |latest| {
        let next: Vec<u64> = latest
            .iter()
            .flat_map(|&display| buttons.iter().map(move |button| button.press(display)))
            .filter(|&display| reached.insert(display))
            .collect();
        (!next.is_empty()).then_some(next)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part1_reachable_numbers() {
        let mut numbers: Vec<u64> = reachable(&buttons(EXAMPLE)).take(4).flatten().collect();
        numbers.sort_unstable();

        assert_eq!(
            numbers,
            [
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ]
        );
    }

    #[test]
    fn part1_buttons_on_zero() {
        let presses: Vec<u64> = buttons("[7] [0->5] [bksp] [*3]")
            .iter()
            .map(|button| button.press(0))
            .collect();

        assert_eq!(presses, [7, 5, 0, 0]);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35_332_647);
    }

    #[test]
    fn part2_overflowing_press_does_nothing() {
        let double = Button::parse("*2");

        assert_eq!(double.press(4096), 8192);
        assert_eq!(double.press(8192), 8192);
    }
}
