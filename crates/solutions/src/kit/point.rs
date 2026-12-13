use std::{
    fmt,
    ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign},
};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub const fn manhattan(self, other: Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn neighbors(self) -> [Self; 4] {
        Direction::ALL.map(|direction| self + direction)
    }

    pub fn neighbors_with_diagonals(self) -> [Self; 8] {
        [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ]
        .map(|(x, y)| self + Self::new(x, y))
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Add<Direction> for Point {
    type Output = Self;

    fn add(self, direction: Direction) -> Self {
        self + direction.offset()
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl AddAssign<Direction> for Point {
    fn add_assign(&mut self, direction: Direction) {
        *self = *self + direction;
    }
}

impl Mul<i64> for Point {
    type Output = Self;

    fn mul(self, factor: i64) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }
}

impl Neg for Point {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub const fn offset(self) -> Point {
        match self {
            Self::North => Point::new(0, -1),
            Self::East => Point::new(1, 0),
            Self::South => Point::new(0, 1),
            Self::West => Point::new(-1, 0),
        }
    }

    pub const fn reverse(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    pub const fn turn_left(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::East => Self::North,
            Self::South => Self::East,
            Self::West => Self::South,
        }
    }

    pub const fn turn_right(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }
}

impl TryFrom<char> for Direction {
    type Error = UnknownDirection;

    fn try_from(symbol: char) -> Result<Self, UnknownDirection> {
        match symbol {
            '^' | 'N' | 'U' => Ok(Self::North),
            '>' | 'E' | 'R' => Ok(Self::East),
            'v' | 'S' | 'D' => Ok(Self::South),
            '<' | 'W' | 'L' => Ok(Self::West),
            _ => Err(UnknownDirection(symbol)),
        }
    }
}

impl TryFrom<u8> for Direction {
    type Error = UnknownDirection;

    fn try_from(symbol: u8) -> Result<Self, UnknownDirection> {
        Self::try_from(char::from(symbol))
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct UnknownDirection(pub char);

impl fmt::Display for UnknownDirection {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{:?} is not a direction", self.0)
    }
}

impl std::error::Error for UnknownDirection {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let point = Point::new(2, -3);

        assert_eq!(point + Point::new(1, 1), Point::new(3, -2));
        assert_eq!(point - Point::new(1, 1), Point::new(1, -4));
        assert_eq!(point * 3, Point::new(6, -9));
        assert_eq!(-point, Point::new(-2, 3));
        assert_eq!(point.manhattan(Point::default()), 5);
    }

    #[test]
    fn directions_point_down_the_screen() {
        assert_eq!(Point::default() + Direction::North, Point::new(0, -1));
        assert_eq!(Point::default() + Direction::South, Point::new(0, 1));
    }

    #[test]
    fn turns() {
        for direction in Direction::ALL {
            assert_eq!(direction.turn_left().turn_right(), direction);
            assert_eq!(direction.turn_right().turn_right(), direction.reverse());
        }
        assert_eq!(Direction::North.turn_right(), Direction::East);
    }

    #[test]
    fn neighbors() {
        let point = Point::new(5, 5);

        assert!(
            point
                .neighbors()
                .iter()
                .all(|neighbor| point.manhattan(*neighbor) == 1)
        );
        assert_eq!(point.neighbors_with_diagonals().len(), 8);
        assert!(!point.neighbors_with_diagonals().contains(&point));
    }

    #[test]
    fn parses_symbols() {
        assert_eq!(Direction::try_from('^'), Ok(Direction::North));
        assert_eq!(Direction::try_from(b'R'), Ok(Direction::East));
        assert_eq!(Direction::try_from('x'), Err(UnknownDirection('x')));
    }
}
