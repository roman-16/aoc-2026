use crate::kit::{Direction, Grid, Point};

pub const TITLE: &str = "Peaceful Parlor";

const OBSTRUCTION: u8 = b'#';
const DAMAGED: u8 = b'.';

const SHAPES: [Shape; 6] = [
    Shape::new(b'|', [Direction::North, Direction::South], 2),
    Shape::new(b'-', [Direction::East, Direction::West], 3),
    Shape::new(b'F', [Direction::East, Direction::South], 5),
    Shape::new(b'7', [Direction::South, Direction::West], 7),
    Shape::new(b'L', [Direction::North, Direction::East], 11),
    Shape::new(b'J', [Direction::North, Direction::West], 13),
];

pub fn part1(input: &str) -> u64 {
    print_time(&deduce(input, Rules::TwoSides))
}

pub fn part2(input: &str) -> u64 {
    let board = deduce(input, Rules::SingleCircuit);
    assert_eq!(board.find(DAMAGED), None, "a damaged trace stays unknown");
    print_time(&board)
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Rules {
    SingleCircuit,
    TwoSides,
}

struct Shape {
    joined: u8,
    print_time: u64,
    symbol: u8,
}

impl Shape {
    const fn new(symbol: u8, joins: [Direction; 2], print_time: u64) -> Self {
        Self {
            joined: bit(joins[0]) | bit(joins[1]),
            print_time,
            symbol,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Sides {
    cut: u8,
    joined: u8,
}

impl Sides {
    const ALL: u8 = 0b1111;

    const fn set(&mut self, direction: Direction, joined: bool) {
        if joined {
            self.joined |= bit(direction);
        } else {
            self.cut |= bit(direction);
        }
    }

    const fn undecided(self) -> u8 {
        Self::ALL & !(self.cut | self.joined)
    }
}

struct Circuit {
    ends: Grid<Point>,
    lengths: Grid<usize>,
    tiles: usize,
}

struct Path {
    ends: [Point; 2],
    length: usize,
}

impl Circuit {
    fn new(board: &Grid<u8>) -> Self {
        let mut ends = Grid::new(board.width(), board.height(), Point::default());
        for point in board.points() {
            ends[point] = point;
        }
        Self {
            ends,
            lengths: board.map(|_| 1),
            tiles: board.iter().filter(|(_, tile)| **tile != OBSTRUCTION).count(),
        }
    }

    fn join(&mut self, point: Point, neighbor: Point) -> Path {
        let ends = [self.ends[point], self.ends[neighbor]];
        let length = self.lengths[ends[0]] + self.lengths[ends[1]];
        self.ends[ends[0]] = ends[1];
        self.ends[ends[1]] = ends[0];
        self.lengths[ends[0]] = length;
        self.lengths[ends[1]] = length;
        Path { ends, length }
    }
}

struct Deduction {
    circuit: Option<Circuit>,
    pending: Vec<Point>,
    sides: Grid<Sides>,
}

impl Deduction {
    fn decide(&mut self, point: Point, direction: Direction, joined: bool) {
        if self.sides[point].undecided() & bit(direction) == 0 {
            return;
        }
        let neighbor = point + direction;
        self.sides[point].set(direction, joined);
        self.pending.push(point);
        if let Some(sides) = self.sides.get_mut(neighbor) {
            sides.set(direction.reverse(), joined);
            self.pending.push(neighbor);
        }
        if joined && let Some(circuit) = &mut self.circuit {
            let path = circuit.join(point, neighbor);
            if path.length < circuit.tiles
                && let Some(closing) = Direction::ALL
                    .into_iter()
                    .find(|&closing| path.ends[0] + closing == path.ends[1])
            {
                self.decide(path.ends[0], closing, false);
            }
        }
    }

    fn settle(&mut self) {
        while let Some(point) = self.pending.pop() {
            let sides = self.sides[point];
            let undecided = sides.undecided();
            let joined = match (sides.joined.count_ones(), sides.cut.count_ones()) {
                _ if undecided == 0 => continue,
                (2, _) => false,
                (_, 2) => true,
                _ => continue,
            };
            for direction in Direction::ALL {
                if undecided & bit(direction) != 0 {
                    self.decide(point, direction, joined);
                }
            }
        }
    }
}

fn deduce(input: &str, rules: Rules) -> Grid<u8> {
    let mut board = Grid::parse(input);
    let mut deduction = Deduction {
        circuit: (rules == Rules::SingleCircuit).then(|| Circuit::new(&board)),
        pending: Vec::new(),
        sides: board.map(|_| Sides::default()),
    };
    for point in board.points() {
        let tile = board[point];
        let shape = SHAPES.iter().find(|shape| shape.symbol == tile);
        for direction in Direction::ALL {
            let known = match shape {
                Some(shape) => Some(shape.joined & bit(direction) != 0),
                None if tile == OBSTRUCTION || board.get(point + direction).is_none() => {
                    Some(false)
                }
                None => None,
            };
            if let Some(joined) = known {
                deduction.decide(point, direction, joined);
            }
        }
    }
    deduction.settle();
    for point in board.points() {
        let sides = deduction.sides[point];
        if board[point] == DAMAGED
            && sides.undecided() == 0
            && let Some(shape) = SHAPES.iter().find(|shape| shape.joined == sides.joined)
        {
            board[point] = shape.symbol;
        }
    }
    board
}

fn print_time(board: &Grid<u8>) -> u64 {
    board
        .iter()
        .filter_map(|(point, &tile)| {
            let shape = SHAPES.iter().find(|shape| shape.symbol == tile)?;
            Some(shape.print_time * position_factor(point))
        })
        .sum()
}

const fn bit(direction: Direction) -> u8 {
    1 << direction as u8
}

const fn position_factor(point: Point) -> u64 {
    (1 + point.y + 1000 * point.x) as u64
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
    "};

    const EXAMPLE_DEDUCED: &str = indoc! {"
        F-7#F7
        L.....
        F..JF.
        L..7..
        F.....
        L-J#LJ
    "};

    const EXAMPLE_REPAIRED: &str = indoc! {"
        F-7#F7
        L7|FJ|
        FJLJFJ
        L7F7L7
        FJ|L7|
        L-J#LJ
    "};

    const FRAME: &str = indoc! {"
        F-7
        |#|
        L-J
    "};

    const LARGER: &str = indoc! {"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........
    "};

    const LARGER_DEDUCED: &str = indoc! {"
        F7F-.....7
        |||F..|L..
        ..||FJL-..
        ...LJF-..J
        L..7#L..-7
        F..JF-.F7|
        |F7#L..|||
        |||F...JLJ
        ||||..---7
        LJLJL----J
    "};

    const LARGER_REPAIRED: &str = indoc! {"
        F7F-7F7F-7
        |||FJ||L7|
        ||||FJL-J|
        |LJLJF---J
        L--7#L---7
        F--JF-7F7|
        |F7#L7||||
        |||F7|LJLJ
        |||||L---7
        LJLJL----J
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 290_521);
    }

    #[test]
    fn part1_frame() {
        assert_eq!(part1(FRAME), 50_104);
    }

    #[test]
    fn part1_larger() {
        assert_eq!(part1(LARGER), 1_853_455);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 662_985);
    }

    #[test]
    fn part2_larger() {
        assert_eq!(part2(LARGER), 2_663_193);
    }

    #[test]
    fn deduces_example_boards() {
        assert_eq!(deduce(EXAMPLE, Rules::TwoSides).to_string(), EXAMPLE_DEDUCED);
        assert_eq!(deduce(LARGER, Rules::TwoSides).to_string(), LARGER_DEDUCED);
    }

    #[test]
    fn repairs_example_boards() {
        assert_eq!(
            deduce(EXAMPLE, Rules::SingleCircuit).to_string(),
            EXAMPLE_REPAIRED
        );
        assert_eq!(
            deduce(LARGER, Rules::SingleCircuit).to_string(),
            LARGER_REPAIRED
        );
    }

    #[test]
    #[should_panic(expected = "a damaged trace stays unknown")]
    fn part2_ambiguous_board() {
        part2("....\n....\n....\n....\n");
    }
}
