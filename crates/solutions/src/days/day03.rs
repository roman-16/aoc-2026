use crate::kit::{Grid, Point};

pub const TITLE: &str = "Foggy Forest";

pub fn part1(input: &str) -> u64 {
    let grid = Grid::parse(input);
    trees(&grid)
        .into_iter()
        .map(|corner| {
            let longest = (grid.width() - corner.x).min(grid.height() - corner.y) - 1;
            (1..=longest)
                .filter(|&side| square(&grid, corner, Point::new(side, 0)))
                .count() as u64
        })
        .sum()
}

pub fn part2(input: &str) -> u64 {
    let grid = Grid::parse(input);
    let trees = trees(&grid);
    trees
        .iter()
        .flat_map(|&corner| trees.iter().map(move |&next| (corner, next - corner)))
        .filter(|&(_, step)| step.x > 0 && step.y >= 0)
        .filter(|&(corner, step)| square(&grid, corner, step))
        .count() as u64
}

fn is_tree(grid: &Grid<u8>, point: Point) -> bool {
    grid.get(point) == Some(&b'#')
}

fn square(grid: &Grid<u8>, corner: Point, step: Point) -> bool {
    let turn = Point::new(-step.y, step.x);
    [corner, corner + step, corner + turn, corner + step + turn]
        .into_iter()
        .all(|point| is_tree(grid, point))
}

fn trees(grid: &Grid<u8>) -> Vec<Point> {
    grid.points().filter(|&point| is_tree(grid, point)).collect()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const UPRIGHT: &[(&str, u64)] = &[
        (
            indoc! {"
                #...#
                .....
                .....
                .....
                #...#
            "},
            1,
        ),
        (
            indoc! {"
                .#..#
                .....
                .....
                .#..#
                .....
            "},
            1,
        ),
        (
            indoc! {"
                .....
                .....
                .##..
                .##..
                .....
            "},
            1,
        ),
        (
            indoc! {"
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "},
            1,
        ),
        (
            indoc! {"
                #..#
                .##.
                .##.
                #..#
            "},
            2,
        ),
        (
            indoc! {"
                #...#
                .....
                ..#.#
                .....
                #.#.#
            "},
            2,
        ),
        (
            indoc! {"
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#
            "},
            2,
        ),
        (
            indoc! {"
                .##..
                .##.#
                .....
                #.##.
                ..##.
            "},
            2,
        ),
        (
            indoc! {"
                #.#.#
                .....
                #.#.#
                .....
                #.#.#
            "},
            5,
        ),
        (
            indoc! {"
                #####
                #####
                #####
                #####
                #####
            "},
            30,
        ),
    ];

    const ANY_ROTATION: &[(&str, u64)] = &[
        (
            indoc! {"
                #...#
                .....
                .....
                .....
                #...#
            "},
            1,
        ),
        (
            indoc! {"
                .#...
                ....#
                .....
                #....
                ...#.
            "},
            1,
        ),
        (
            indoc! {"
                ..#..
                .....
                #...#
                .....
                ..#..
            "},
            1,
        ),
        (
            indoc! {"
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....
            "},
            1,
        ),
        (
            indoc! {"
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#
            "},
            6,
        ),
        (
            indoc! {"
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..
            "},
            6,
        ),
        (
            indoc! {"
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "},
            5,
        ),
        (
            indoc! {"
                #######
                #######
                #######
                #######
                #######
                #######
                #######
            "},
            196,
        ),
    ];

    #[test]
    fn part1_examples() {
        for &(map, squares) in UPRIGHT {
            assert_eq!(part1(map), squares, "{map}");
        }
    }

    #[test]
    fn part1_rectangular_map() {
        let map = indoc! {"
            .#.#
            ....
            .#.#
        "};

        assert_eq!(part1(map), 1);
    }

    #[test]
    fn part2_examples() {
        for &(map, squares) in ANY_ROTATION {
            assert_eq!(part2(map), squares, "{map}");
        }
    }
}
