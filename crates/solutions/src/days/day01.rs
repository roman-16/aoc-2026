use itertools::Itertools;

use crate::kit::all_numbers;

pub const TITLE: &str = "Dusty Shed";

pub fn part1(input: &str) -> u64 {
    product(id_counts(input).k_largest_by_key(3, |&(_, count)| count))
}

pub fn part2(input: &str) -> u64 {
    product(id_counts(input).k_smallest_by_key(3, |&(_, count)| count))
}

fn id_counts(input: &str) -> impl Iterator<Item = (u64, usize)> {
    all_numbers::<u64>(input).counts().into_iter()
}

fn product(id_counts: impl Iterator<Item = (u64, usize)>) -> u64 {
    id_counts.map(|(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186_276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193_050);
    }
}
