use std::{iter, ops::RangeInclusive};

use itertools::Itertools;

pub const TITLE: &str = "Sprawling Warehouse";

const PI_ITEM: i64 = 2026;

type Span = RangeInclusive<i64>;

pub fn part1(input: &str) -> i64 {
    run(&program(input), PI_ITEM)
}

pub fn part2(input: &str) -> u64 {
    locations(&program(input), PI_ITEM)
        .iter()
        .map(|span| span.end().abs_diff(*span.start()) + 1)
        .sum()
}

#[derive(Clone, Copy)]
enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

impl Operation {
    const fn apply(self, acc: i64) -> i64 {
        match self {
            Self::Add(addend) => acc + addend,
            Self::SubtractFrom(minuend) => minuend - acc,
        }
    }

    fn undo(self, span: &Span) -> Span {
        match self {
            Self::Add(addend) => span.start() - addend..=span.end() - addend,
            Self::SubtractFrom(minuend) => minuend - span.end()..=minuend - span.start(),
        }
    }
}

#[derive(Clone, Copy)]
enum Guard {
    Above(i64),
    Always,
    Below(i64),
}

impl Guard {
    const fn runs(self) -> Span {
        match self {
            Self::Above(limit) => limit + 1..=i64::MAX,
            Self::Always => i64::MIN..=i64::MAX,
            Self::Below(limit) => i64::MIN..=limit - 1,
        }
    }

    const fn skips(self) -> Option<Span> {
        match self {
            Self::Above(limit) => Some(i64::MIN..=limit),
            Self::Always => None,
            Self::Below(limit) => Some(limit..=i64::MAX),
        }
    }
}

#[derive(Clone, Copy)]
struct Instruction {
    guard: Guard,
    operation: Operation,
}

impl Instruction {
    fn parse(line: &str) -> Self {
        let (assignment, guard) = line
            .split_once(" if acc ")
            .map_or((line, None), |(assignment, guard)| (assignment, Some(guard)));
        let expression = assignment
            .strip_prefix("acc = ")
            .expect("an assignment to acc");
        let operation = expression.strip_prefix("acc + ").map_or_else(
            || {
                let minuend = expression
                    .strip_suffix(" - acc")
                    .expect("acc + X or X - acc");
                Operation::SubtractFrom(minuend.parse().expect("a number"))
            },
            |addend| Operation::Add(addend.parse().expect("a number")),
        );
        let guard = guard.map_or(Guard::Always, |guard| {
            let (comparison, limit) = guard.split_once(' ').expect("a comparison and a limit");
            let limit = limit.parse().expect("a number");
            match comparison {
                "<" => Guard::Below(limit),
                ">" => Guard::Above(limit),
                _ => panic!("unknown comparison {comparison:?}"),
            }
        });
        Self { guard, operation }
    }

    fn apply(self, acc: i64) -> i64 {
        if self.guard.runs().contains(&acc) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    fn sources(self, results: &[Span]) -> Vec<Span> {
        let runs = self.guard.runs();
        let ran = results
            .iter()
            .filter_map(|result| overlap(&self.operation.undo(result), &runs));
        let skipped = self.guard.skips().into_iter().flat_map(|skips| {
            results
                .iter()
                .filter_map(move |result| overlap(result, &skips))
        });
        ran.chain(skipped)
            .sorted_unstable_by_key(|span| *span.start())
            .coalesce(|first, second| {
                if *second.start() <= first.end() + 1 {
                    Ok(*first.start()..=*first.end().max(second.end()))
                } else {
                    Err((first, second))
                }
            })
            .collect()
    }
}

fn overlap(first: &Span, second: &Span) -> Option<Span> {
    let span = *first.start().max(second.start())..=*first.end().min(second.end());
    (!span.is_empty()).then_some(span)
}

fn program(input: &str) -> Vec<Instruction> {
    input.lines().map(Instruction::parse).collect()
}

fn run(program: &[Instruction], location: i64) -> i64 {
    program
        .iter()
        .fold(location, |acc, instruction| instruction.apply(acc))
}

fn locations(program: &[Instruction], item: i64) -> Vec<Span> {
    program
        .iter()
        .rev()
        .fold(iter::once(item..=item).collect(), |results, instruction| {
            instruction.sources(&results)
        })
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn single_instructions() {
        let add_then_subtract = program("acc = acc + -3\nacc = 93 - acc");
        assert_eq!(run(&add_then_subtract, 11), 85);

        let guarded = Instruction::parse("acc = acc + 10 if acc < 100");
        assert_eq!(guarded.apply(90), 100);
        assert_eq!(guarded.apply(100), 100);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }

    #[test]
    fn part2_locations() {
        let found: Vec<i64> = locations(&program(EXAMPLE), PI_ITEM)
            .into_iter()
            .flatten()
            .collect();
        assert_eq!(
            found,
            [
                412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
                455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
                496, 497, 498, 503, 504, 507,
            ]
        );
    }
}
