use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use itertools::Itertools;

use crate::kit::{Direction, Grid, Point};

pub const TITLE: &str = "Icy Expanse";

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

pub fn part1(input: &str) -> u64 {
    input
        .split("\n\n")
        .map(|region| mazes(region).iter().map(Maze::shortest_route).sum::<u64>())
        .product()
}

pub fn part2(input: &str) -> u64 {
    input
        .split("\n\n")
        .map(|region| fewest_broadcasts(&mazes(region)))
        .product()
}

fn mazes(region: &str) -> Vec<Maze> {
    let map = Grid::parse(region);
    map.iter()
        .filter(|&(_, &tile)| tile == ROBOT)
        .map(|(robot, _)| Maze::explore(&map, robot))
        .collect()
}

struct Maze {
    moves: Vec<[usize; 4]>,
    robot: usize,
    shelter: usize,
}

impl Maze {
    fn explore(map: &Grid<u8>, robot: Point) -> Self {
        let mut cells = vec![robot];
        let mut indices = HashMap::from([(robot, 0)]);
        let mut next = 0;
        while let Some(&cell) = cells.get(next) {
            for neighbor in map.neighbors(cell) {
                if map[neighbor] != CRYSTAL && !indices.contains_key(&neighbor) {
                    indices.insert(neighbor, cells.len());
                    cells.push(neighbor);
                }
            }
            next += 1;
        }
        let moves = cells
            .iter()
            .enumerate()
            .map(|(index, &cell)| {
                Direction::ALL.map(|direction| {
                    indices
                        .get(&(cell + direction))
                        .copied()
                        .unwrap_or(index)
                })
            })
            .collect();
        let shelter = cells
            .iter()
            .position(|&cell| map[cell] == SHELTER)
            .expect("every robot's maze has a shelter");
        Self {
            moves,
            robot: indices[&robot],
            shelter,
        }
    }

    const fn size(&self) -> usize {
        self.moves.len()
    }

    fn step(&self, cell: usize, direction: Direction) -> usize {
        self.moves[cell][direction as usize]
    }

    fn arrivals(&self, cell: usize, direction: Direction) -> impl Iterator<Item = usize> {
        let behind = self.step(cell, direction.reverse());
        let blocked = self.step(cell, direction) == cell;
        (behind != cell)
            .then_some(behind)
            .into_iter()
            .chain(blocked.then_some(cell))
    }

    fn shortest_route(&self) -> u64 {
        let mut reached = vec![false; self.size()];
        reached[self.robot] = true;
        let mut queue = VecDeque::from([(self.robot, 0)]);
        while let Some((cell, distance)) = queue.pop_front() {
            if cell == self.shelter {
                return distance;
            }
            for direction in Direction::ALL {
                let next = self.step(cell, direction);
                if !reached[next] {
                    reached[next] = true;
                    queue.push_back((next, distance + 1));
                }
            }
        }
        panic!("a robot can't reach its shelter")
    }
}

struct Pair {
    distances: Vec<Option<u32>>,
    first: usize,
    second: usize,
    width: usize,
}

impl Pair {
    fn new(mazes: &[Maze], first: usize, second: usize) -> Self {
        let (first_maze, second_maze) = (&mazes[first], &mazes[second]);
        let width = second_maze.size();
        let mut distances = vec![None; first_maze.size() * width];
        distances[first_maze.shelter * width + second_maze.shelter] = Some(0);
        let mut queue = VecDeque::from([(first_maze.shelter, second_maze.shelter, 0)]);
        while let Some((first_cell, second_cell, distance)) = queue.pop_front() {
            for direction in Direction::ALL {
                for from_first in first_maze.arrivals(first_cell, direction) {
                    for from_second in second_maze.arrivals(second_cell, direction) {
                        let slot = &mut distances[from_first * width + from_second];
                        if slot.is_none() {
                            *slot = Some(distance + 1);
                            queue.push_back((from_first, from_second, distance + 1));
                        }
                    }
                }
            }
        }
        Self {
            distances,
            first,
            second,
            width,
        }
    }

    fn distance(&self, robots: &[usize]) -> Option<u32> {
        self.distances[robots[self.first] * self.width + robots[self.second]]
    }
}

fn fewest_broadcasts(mazes: &[Maze]) -> u64 {
    let pairs: Vec<Pair> = (0..mazes.len())
        .array_combinations()
        .map(|[first, second]| Pair::new(mazes, first, second))
        .collect();
    let lower_bound = |robots: &[usize]| {
        pairs
            .iter()
            .try_fold(0, |bound, pair| Some(bound.max(pair.distance(robots)?)))
    };
    let start: Vec<usize> = mazes.iter().map(|maze| maze.robot).collect();
    let goal: Vec<usize> = mazes.iter().map(|maze| maze.shelter).collect();
    let start_bound = lower_bound(&start).expect("the robots can reach their shelters together");
    let mut fewest = HashMap::from([(start.clone(), 0)]);
    let mut frontier = BinaryHeap::from([Reverse((start_bound, 0, start))]);
    while let Some(Reverse((_, broadcasts, robots))) = frontier.pop() {
        if robots == goal {
            return u64::from(broadcasts);
        }
        if fewest[&robots] < broadcasts {
            continue;
        }
        for direction in Direction::ALL {
            let next: Vec<usize> = mazes
                .iter()
                .zip(&robots)
                .map(|(maze, &cell)| maze.step(cell, direction))
                .collect();
            if fewest.get(&next).is_some_and(|&known| known <= broadcasts + 1) {
                continue;
            }
            if let Some(bound) = lower_bound(&next) {
                fewest.insert(next.clone(), broadcasts + 1);
                frontier.push(Reverse((broadcasts + 1 + bound, broadcasts + 1, next)));
            }
        }
    }
    panic!("the robots can't reach their shelters together")
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const THREE_ROBOTS: &str = indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################
    "};

    const FOUR_ROBOTS: &str = indoc! {"
        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################
    "};

    const DEEP: &str = indoc! {"
        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
    "};

    fn example() -> String {
        [THREE_ROBOTS, FOUR_ROBOTS, DEEP].join("\n")
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&example()), 48_384);
    }

    #[test]
    fn part1_regions() {
        assert_eq!(part1(THREE_ROBOTS), 28);
        assert_eq!(part1(FOUR_ROBOTS), 36);
        assert_eq!(part1(DEEP), 48);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&example()), 11_424);
    }

    #[test]
    fn part2_regions() {
        assert_eq!(part2(THREE_ROBOTS), 21);
        assert_eq!(part2(FOUR_ROBOTS), 16);
        assert_eq!(part2(DEEP), 34);
    }
}
