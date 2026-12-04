pub const TITLE: &str = "Perilous Pier";

const ILLEGIBLE: u8 = b'?';

pub fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(|barcode| instructions(barcode.as_bytes()))
        .sum()
}

pub fn part2(input: &str) -> u64 {
    instructions(input.lines().collect::<String>().as_bytes())
}

fn instructions(barcode: &[u8]) -> u64 {
    (1..=barcode.len().max(1))
        .find(|&period| repeats(barcode, period))
        .expect("the whole barcode is a period") as u64
}

fn repeats(barcode: &[u8], period: usize) -> bool {
    (0..period).all(|start| {
        let mut known = barcode[start..]
            .iter()
            .step_by(period)
            .filter(|&&color| color != ILLEGIBLE);
        known
            .next()
            .is_none_or(|first| known.all(|color| color == first))
    })
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part1_each_barcode() {
        let counts: Vec<u64> = EXAMPLE
            .lines()
            .map(|barcode| instructions(barcode.as_bytes()))
            .collect();

        assert_eq!(counts, [3, 2, 5, 4, 1, 1]);
    }

    #[test]
    fn part1_unknown_colors_split_the_chain() {
        assert_eq!(part1("o?v"), 3);
    }

    #[test]
    fn part2_example() {
        let document = indoc! {"
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
        "};

        assert_eq!(part2(document), 16);
    }
}
