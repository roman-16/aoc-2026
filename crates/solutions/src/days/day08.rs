use crate::kit::numbers;

pub const TITLE: &str = "Word Pass";

const START_ADDED_BY_PROTOCOL: u64 = 100_000_000_000_000;

pub fn part1(input: &str) -> String {
    password(input, 0)
}

pub fn part2(input: &str) -> String {
    password(input, START_ADDED_BY_PROTOCOL)
}

fn password(input: &str, start_added: u64) -> String {
    let (seed, parameters) = input
        .split_once('\n')
        .expect("the seed, then the parameters");
    let seed = seed.strip_prefix("Seed: ").expect("a seed").as_bytes();
    let [start, length]: [u64; 2] = numbers(parameters);
    let first = start + start_added - 1;
    (first..first + length)
        .map(|position| char::from(letter(seed, position)))
        .collect()
}

fn letter(seed: &[u8], mut position: u64) -> u8 {
    let seed_length = seed.len() as u64;
    while position >= seed_length {
        let step = step_appending(position - seed_length);
        let string_before = seed_length + step * (step - 1) / 2;
        let source = 2 * step - 2 - (position - string_before);
        assert!(
            source < string_before,
            "step {step} copies letters the string doesn't have yet"
        );
        position = source;
    }
    seed[position as usize]
}

const fn step_appending(position_past_seed: u64) -> u64 {
    u64::midpoint(1, (8 * position_past_seed + 1).isqrt())
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn part1_walkthrough_string() {
        let whole = "Seed: abcde\nPassword start: 1\nPassword length: 71\n";

        assert_eq!(
            part1(whole),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }

    #[test]
    #[should_panic(expected = "step 2 copies letters the string doesn't have yet")]
    fn part1_seed_too_short() {
        part1("Seed: a\nPassword start: 3\nPassword length: 1\n");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
