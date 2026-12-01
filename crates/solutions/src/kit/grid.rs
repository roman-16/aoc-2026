use std::{
    fmt,
    ops::{Index, IndexMut},
};

use super::point::Point;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Grid<T> {
    cells: Vec<T>,
    height: i64,
    width: i64,
}

impl Grid<u8> {
    pub fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let width = rows.first().map_or(0, |row| row.len());
        assert!(
            rows.iter().all(|row| row.len() == width),
            "grid rows differ in length"
        );

        Self {
            cells: rows.concat(),
            height: rows.len() as i64,
            width: width as i64,
        }
    }
}

impl<T> Grid<T> {
    pub fn new(width: i64, height: i64, fill: T) -> Self
    where
        T: Clone,
    {
        Self {
            cells: vec![fill; (width * height) as usize],
            height,
            width,
        }
    }

    pub const fn contains(&self, point: Point) -> bool {
        point.x >= 0 && point.x < self.width && point.y >= 0 && point.y < self.height
    }

    pub fn find(&self, value: T) -> Option<Point>
    where
        T: Copy + PartialEq,
    {
        self.iter()
            .find_map(|(point, cell)| (*cell == value).then_some(point))
    }

    pub fn get(&self, point: Point) -> Option<&T> {
        self.index_of(point).map(|index| &self.cells[index])
    }

    pub fn get_mut(&mut self, point: Point) -> Option<&mut T> {
        self.index_of(point).map(|index| &mut self.cells[index])
    }

    pub const fn height(&self) -> i64 {
        self.height
    }

    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.points().zip(&self.cells)
    }

    pub fn map<U>(&self, convert: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            cells: self.cells.iter().map(convert).collect(),
            height: self.height,
            width: self.width,
        }
    }

    pub fn neighbors(&self, point: Point) -> impl Iterator<Item = Point> {
        point
            .neighbors()
            .into_iter()
            .filter(|neighbor| self.contains(*neighbor))
    }

    pub fn neighbors_with_diagonals(&self, point: Point) -> impl Iterator<Item = Point> {
        point
            .neighbors_with_diagonals()
            .into_iter()
            .filter(|neighbor| self.contains(*neighbor))
    }

    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let width = self.width;
        (0..self.height).flat_map(move |y| (0..width).map(move |x| Point::new(x, y)))
    }

    pub const fn width(&self) -> i64 {
        self.width
    }

    const fn index_of(&self, point: Point) -> Option<usize> {
        if self.contains(point) {
            Some((point.y * self.width + point.x) as usize)
        } else {
            None
        }
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    fn index(&self, point: Point) -> &T {
        self.get(point).unwrap_or_else(|| {
            panic!(
                "{point:?} is outside the {}x{} grid",
                self.width, self.height
            )
        })
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, point: Point) -> &mut T {
        let (width, height) = (self.width, self.height);
        self.get_mut(point)
            .unwrap_or_else(|| panic!("{point:?} is outside the {width}x{height} grid"))
    }
}

impl fmt::Display for Grid<u8> {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        if self.width == 0 {
            return Ok(());
        }
        for row in self.cells.chunks(self.width as usize) {
            writeln!(formatter, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const MAZE: &str = indoc! {"
        #S.
        .#E
    "};

    #[test]
    fn parses_rows_into_cells() {
        let grid = Grid::parse(MAZE);

        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid[Point::new(1, 0)], b'S');
        assert_eq!(grid.find(b'E'), Some(Point::new(2, 1)));
        assert_eq!(grid.get(Point::new(3, 0)), None);
        assert_eq!(grid.to_string(), MAZE);
        assert_eq!(Grid::parse("").to_string(), "");
    }

    #[test]
    fn keeps_neighbors_inside() {
        let grid = Grid::parse(MAZE);
        let corner: Vec<Point> = grid.neighbors(Point::new(0, 0)).collect();

        assert_eq!(corner, [Point::new(1, 0), Point::new(0, 1)]);
        assert_eq!(grid.neighbors_with_diagonals(Point::new(0, 0)).count(), 3);
    }

    #[test]
    fn maps_and_writes_cells() {
        let mut grid = Grid::parse(MAZE).map(|&cell| cell == b'#');
        grid[Point::new(2, 1)] = true;

        assert_eq!(grid.iter().filter(|(_, wall)| **wall).count(), 3);
        assert!(Grid::new(2, 2, 0).iter().all(|(_, cell)| *cell == 0));
    }

    #[test]
    #[should_panic(expected = "outside the 3x2 grid")]
    fn rejects_points_outside() {
        let _ = Grid::parse(MAZE)[Point::new(-1, 0)];
    }

    #[test]
    #[should_panic(expected = "rows differ in length")]
    fn rejects_ragged_rows() {
        Grid::parse("ab\nc");
    }
}
