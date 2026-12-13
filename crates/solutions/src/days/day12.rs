use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use crate::kit::{Direction, Grid, Point};

pub const TITLE: &str = "Unfathomable Workshop";

const EXPANSIONS: usize = 8;
const FLOOR: u8 = b'.';
const WORKSHOP: u8 = b'T';

type Doors = [[Option<u64>; 4]; 4];

const FLOOR_CELL: Doors = [[Some(0); 4]; 4];
const WALL_CELL: Doors = [[None; 4]; 4];

pub fn part1(input: &str) -> u64 {
    fewest_steps(input, EXPANSIONS)
}

fn fewest_steps(input: &str, expansions: usize) -> u64 {
    let rooms = rooms(input);
    let mundane = deploy_mundane(&rooms);
    let expanded = (0..expansions).fold(deploy_recursively(&rooms, &mundane), |deployed, _| {
        deploy_recursively(&rooms, &deployed)
    });
    expanded[&WORKSHOP][Direction::West as usize][Direction::East as usize]
        .expect("the front door leads to the receiving department")
}

struct Room {
    mundane: Grid<u8>,
    name: u8,
    recursive: Grid<u8>,
}

fn rooms(input: &str) -> Vec<Room> {
    input
        .split("Room \"")
        .skip(1)
        .map(|room| {
            let (name, diagrams) = room
                .split_once("\":")
                .expect("a room's name ends in a quote");
            let (recursive, mundane) = diagrams
                .trim()
                .split_once("\n\n")
                .expect("a room has two diagrams");
            Room {
                mundane: Grid::parse(mundane),
                name: name.as_bytes()[0],
                recursive: Grid::parse(recursive),
            }
        })
        .collect()
}

fn deploy_mundane(rooms: &[Room]) -> HashMap<u8, Doors> {
    rooms
        .iter()
        .map(|room| {
            let cells = room.mundane.map(|&tile| {
                if tile == FLOOR {
                    FLOOR_CELL
                } else {
                    WALL_CELL
                }
            });
            (room.name, connect(&cells))
        })
        .collect()
}

fn deploy_recursively(rooms: &[Room], deployed: &HashMap<u8, Doors>) -> HashMap<u8, Doors> {
    rooms
        .iter()
        .map(|room| (room.name, connect(&room.recursive.map(|name| deployed[name]))))
        .collect()
}

fn connect(children: &Grid<Doors>) -> Doors {
    Direction::ALL.map(|entrance| {
        let steps = fewest_steps_from(children, entrance);
        Direction::ALL.map(|exit| steps[door(children, exit)][exit as usize])
    })
}

fn door<T>(grid: &Grid<T>, side: Direction) -> Point {
    let middle = grid.width() / 2;
    Point::new(middle, middle) + side.offset() * middle
}

fn fewest_steps_from(children: &Grid<Doors>, entrance: Direction) -> Grid<[Option<u64>; 4]> {
    let mut steps = Grid::new(children.width(), children.height(), [None; 4]);
    let mut frontier = BinaryHeap::from([Reverse((0, door(children, entrance), entrance))]);
    while let Some(Reverse((taken, cell, side))) = frontier.pop() {
        if steps[cell][side as usize].is_some() {
            continue;
        }
        steps[cell][side as usize] = Some(taken);
        let inside = Direction::ALL.into_iter().filter_map(|other| {
            children[cell][side as usize][other as usize].map(|walk| (taken + walk, cell, other))
        });
        let across = Some((taken + 1, cell + side, side.reverse()))
            .filter(|&(_, neighbor, _)| children.contains(neighbor));
        for (next_taken, next_cell, next_side) in inside.chain(across) {
            if steps[next_cell][next_side as usize].is_none() {
                frontier.push(Reverse((next_taken, next_cell, next_side)));
            }
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {r#"
        Room "T":

        92tt9
        2929t
        TTt2T
        ttt29
        99t9t

        ##.##
        ##..#
        ..#..
        #...#
        ##.##


        Room "t":

        t9tt9
        9t2tt
        t9t9t
        tt22t
        9tt29

        ##.##
        ##..#
        ..#..
        #..##
        ##.##


        Room "9":

        92229
        ttt9t
        t2ttt
        t9t29
        9tt9t

        ##.##
        ###.#
        ..#..
        #.###
        ##.##


        Room "2":

        92299
        222t2
        222t2
        9t222
        29229

        ##.##
        #..##
        ..#..
        ##..#
        ##.##
    "#};

    #[test]
    fn fewest_steps_without_expansions() {
        assert_eq!(fewest_steps(EXAMPLE, 0), 40);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 19_472_200);
    }
}
