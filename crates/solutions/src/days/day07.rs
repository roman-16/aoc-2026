use std::collections::{BTreeMap, HashMap};

use num_integer::gcd;

use crate::kit::{Point, numbers};

pub const TITLE: &str = "Lava Flows";

#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Unknown<'a> {
    sought: bool,
    name: &'a str,
}

#[derive(Default)]
struct Equation<'a> {
    terms: BTreeMap<Unknown<'a>, i64>,
    value: Point,
}

impl<'a> Equation<'a> {
    fn parse(line: &'a str, sought: &str) -> Self {
        let unknown = |name: &'a str| Unknown {
            sought: name == sought,
            name,
        };
        let (name, place) = line.split_once(" is ").expect("a name, is and a place");
        let mut equation = Self::default();

        if let Some(coordinates) = place.strip_prefix("at ") {
            let [x, y] = numbers(coordinates);
            equation.add(unknown(name), 1);
            equation.value = Point::new(x, y);
        } else if let Some(ends) = place.strip_prefix("between ") {
            let (first, second) = ends.split_once(" and ").expect("two locations");
            equation.add(unknown(name), 2);
            equation.add(unknown(first), -1);
            equation.add(unknown(second), -1);
        } else {
            let (offset, origin) = place
                .split_once(" from ")
                .expect("an offset from a location");
            let [x, y] = numbers(offset);
            equation.add(unknown(name), 1);
            equation.add(unknown(origin), -1);
            equation.value = Point::new(x, y);
        }
        equation
    }

    fn add(&mut self, unknown: Unknown<'a>, coefficient: i64) {
        let sum = self.terms.entry(unknown).or_default();
        *sum += coefficient;
        if *sum == 0 {
            self.terms.remove(&unknown);
        }
    }

    fn eliminate(&mut self, pivot: &Self) {
        let (&unknown, &leading) = pivot.terms.first_key_value().expect("a pivot has terms");
        let common = gcd(leading, self.terms[&unknown]);
        let keep = leading / common;
        let take = self.terms[&unknown] / common;

        for coefficient in self.terms.values_mut() {
            *coefficient *= keep;
        }
        for (&unknown, &coefficient) in &pivot.terms {
            self.add(unknown, -coefficient * take);
        }
        self.value = self.value * keep - pivot.value * take;

        let content = self
            .terms
            .values()
            .fold(gcd(self.value.x, self.value.y), |content, &coefficient| {
                gcd(content, coefficient)
            });
        if content > 1 {
            for coefficient in self.terms.values_mut() {
                *coefficient /= content;
            }
            self.value = Point::new(self.value.x / content, self.value.y / content);
        }
    }
}

pub fn part1(input: &str) -> String {
    locate(input, "SHOVEL")
}

pub fn part2(input: &str) -> String {
    locate(input, "X")
}

fn locate(input: &str, sought: &str) -> String {
    let mut pivots: HashMap<Unknown, Equation> = HashMap::new();
    for line in input.lines() {
        let mut equation = Equation::parse(line, sought);
        while let Some(pivot) = equation
            .terms
            .keys()
            .find_map(|unknown| pivots.get(unknown))
        {
            equation.eliminate(pivot);
        }
        if let Some(&leading) = equation.terms.keys().next() {
            pivots.insert(leading, equation);
        }
    }

    let solved = Unknown {
        sought: true,
        name: sought,
    };
    let Some(Equation { terms, value }) = pivots.get(&solved) else {
        panic!("the instructions don't pin down {sought}");
    };
    let coefficient = terms[&solved];
    format!("{},{}", value.x / coefficient, value.y / coefficient)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    #[test]
    fn part1_location_described_twice() {
        assert_eq!(
            part1(&format!("C is +0,+0 from H\n{EXAMPLE}")),
            "10185,13797"
        );
    }

    #[test]
    fn part1_walkthrough_locations() {
        assert_eq!(locate(EXAMPLE, "B"), "10623,13546");
        assert_eq!(locate(EXAMPLE, "D"), "10501,13717");
        assert_eq!(locate(EXAMPLE, "C"), "10410,13777");
    }

    #[test]
    fn part2_locations_pinned_down_together() {
        let instructions = indoc! {"
            P is at 5,5
            P is between X and Y
            Y is +2,+0 from X
        "};

        assert_eq!(part2(instructions), "4,5");
    }
}
