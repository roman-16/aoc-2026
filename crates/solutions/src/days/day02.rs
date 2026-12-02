use std::iter;

pub const TITLE: &str = "Fulminating Farmland";

const COLORS: &[u8] = b"roygbv";
const RED: usize = 0;

pub fn part1(input: &str) -> u64 {
    travel(colors(input))
}

pub fn part2(input: &str) -> u64 {
    let mut left = [0; COLORS.len()];
    colors(input).for_each(|color| left[color] += 1);

    let mut current = RED;
    travel(iter::from_fn(|| {
        current = (1..=COLORS.len())
            .rev()
            .map(|distance| (current + distance) % COLORS.len())
            .find(|&color| left[color] > 0)?;
        left[current] -= 1;
        Some(current)
    }))
}

fn colors(input: &str) -> impl Iterator<Item = usize> {
    input.trim().bytes().map(|letter| {
        COLORS
            .iter()
            .position(|&color| color == letter)
            .expect("a waypoint color")
    })
}

fn travel(program: impl Iterator<Item = usize>) -> u64 {
    program
        .scan(RED, |current, next| {
            let distance = (next + COLORS.len() - *current - 1) % COLORS.len() + 1;
            *current = next;
            Some(distance as u64)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
