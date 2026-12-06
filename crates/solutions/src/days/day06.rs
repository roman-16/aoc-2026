use std::collections::{HashMap, HashSet, VecDeque};

use crate::kit::{Grid, Point};

pub const TITLE: &str = "Obscured Airfield";

const ANCHORS: [(u64, Point); 3] = [
    (1, Point::new(47, 30)),
    (2, Point::new(29, 59)),
    (3, Point::new(56, 35)),
];
const LAST_LIGHT: u64 = 2026;
const ORIENTATIONS: [fn(Point) -> Point; 8] = [
    |point| point,
    |point| Point::new(-point.y, point.x),
    |point| Point::new(-point.x, -point.y),
    |point| Point::new(point.y, -point.x),
    |point| Point::new(-point.x, point.y),
    |point| Point::new(point.y, point.x),
    |point| Point::new(point.x, -point.y),
    |point| Point::new(-point.y, -point.x),
];

type Wiring = HashMap<u64, HashSet<u64>>;

pub fn part1(input: &str) -> u64 {
    let lights = layout(&wiring(input));
    let side = lights.width();
    assert!(side % 2 == 1, "a {side}x{side} grid has no single middle");
    lights[Point::new(side / 2, side / 2)]
}

pub fn part2(input: &str) -> String {
    coordinates(input, &ANCHORS, LAST_LIGHT)
}

fn coordinates(input: &str, anchors: &[(u64, Point)], light: u64) -> String {
    let lights = layout(&wiring(input));
    let position = |light| lights.find(light).expect("a light with that ID");
    let anchored: Vec<(Point, Point)> = anchors
        .iter()
        .map(|&(light, at)| (position(light), at))
        .collect();

    let Point { x, y } = ORIENTATIONS
        .iter()
        .find_map(|orient| {
            let (first, at) = anchored[0];
            let offset = at - orient(first);
            anchored
                .iter()
                .all(|&(position, at)| orient(position) + offset == at)
                .then(|| orient(position(light)) + offset)
        })
        .expect("an orientation that puts every anchor in place");
    format!("{x},{y}")
}

fn wiring(input: &str) -> Wiring {
    let mut wiring = Wiring::new();
    for line in input.lines() {
        let (light, connections) = line
            .split_once('-')
            .expect("a light, a dash and its connections");
        let light = light.parse().expect("a light ID");
        for other in connections.split(',') {
            let other = other.parse().expect("a light ID");
            wiring.entry(light).or_default().insert(other);
            wiring.entry(other).or_default().insert(light);
        }
    }
    wiring
}

fn layout(wiring: &Wiring) -> Grid<u64> {
    let side = wiring.len().isqrt() as i64;
    assert_eq!(side * side, wiring.len() as i64, "the lights form a square");

    let mut corners: Vec<u64> = wiring
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&light, _)| light)
        .collect();
    corners.sort_unstable();

    let origin = corners[0];
    let from_origin = distances(wiring, origin);
    let across = *corners
        .iter()
        .find(|corner| from_origin[corner] == side - 1)
        .expect("a corner one side away from the origin");
    let from_across = distances(wiring, across);

    let mut lights = Grid::new(side, side, 0);
    for (&light, &diagonal) in &from_origin {
        let antidiagonal = from_across[&light];
        let x = (diagonal - antidiagonal + side - 1) / 2;
        let y = (diagonal + antidiagonal - side + 1) / 2;
        lights[Point::new(x, y)] = light;
    }
    lights
}

fn distances(wiring: &Wiring, start: u64) -> HashMap<u64, i64> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(light) = queue.pop_front() {
        let next = distances[&light] + 1;
        for &neighbor in &wiring[&light] {
            distances.entry(neighbor).or_insert_with(|| {
                queue.push_back(neighbor);
                next
            });
        }
    }
    distances
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part1_layout_is_the_mirrored_picture() {
        let lights: Vec<u64> = layout(&wiring(EXAMPLE))
            .iter()
            .map(|(_, &light)| light)
            .collect();

        assert_eq!(lights, [2, 9, 4, 5, 6, 1, 7, 8, 3]);
    }

    #[test]
    fn part1_connection_listed_both_ways() {
        assert_eq!(part1(&format!("{EXAMPLE}6-1\n")), 6);
    }

    #[test]
    fn part2_example() {
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];

        assert_eq!(coordinates(EXAMPLE, &anchors, 7), "12,22");
    }
}
