# Advent of Code 2026

Solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

## Progress

<!-- progress -->

| Day | Puzzle                                                        | Part 1   | Part 2   |
| --: | :------------------------------------------------------------ | :------- | :------- |
|   1 | [Dusty Shed](https://adventofcode.com/2026/day/1)             | ★ 37 µs  | ★ 37 µs  |
|   2 | [Fulminating Farmland](https://adventofcode.com/2026/day/2)   | ★ 735 ns | ★ 3.0 µs |
|   3 | [Foggy Forest](https://adventofcode.com/2026/day/3)           | ★ 135 µs | ★ 3.8 ms |
|   4 | [Perilous Pier](https://adventofcode.com/2026/day/4)          | ★ 133 µs | ★ 124 µs |
|   5 | [Rhythmic Factory](https://adventofcode.com/2026/day/5)       | ★ 24 µs  | ★ 1.8 ms |
|   6 | [Obscured Airfield](https://adventofcode.com/2026/day/6)      | ★ 647 µs | ★ 649 µs |
|   7 | [Lava Flows](https://adventofcode.com/2026/day/7)             | ★ 311 µs | ★ 310 µs |
|   8 | [Word Pass](https://adventofcode.com/2026/day/8)              | ★ 305 ns | ★ 1.0 µs |
|   9 | [Peaceful Parlor](https://adventofcode.com/2026/day/9)        | ★ 711 µs | ★ 1.1 ms |
|  10 | [Icy Expanse](https://adventofcode.com/2026/day/10)           | ★ 352 µs | ★ 37 ms  |
|  11 | [Sprawling Warehouse](https://adventofcode.com/2026/day/11)   | ★ 7.5 µs | ★ 8.2 ms |
|  12 | [Unfathomable Workshop](https://adventofcode.com/2026/day/12) | ★ 30 ms  | ★        |

**Total 85 ms** on 13th Gen Intel(R) Core(TM) i5-13600KF.

<!-- /progress -->

## Setup

1. Install [devbox](https://www.jetify.com/devbox) and [direnv](https://direnv.net), then run `direnv allow` here. The shell brings the pinned Rust toolchain, just, bacon, dprint, typos and actionlint.
2. Copy `.env.example` to `.env` and set `AOC_SESSION` to the `session` cookie of adventofcode.com, which the browser's developer tools show under cookies. It lasts about a month.

## Commands

| Command                    | Does                                                                          |
| -------------------------- | ----------------------------------------------------------------------------- |
| `just new [day]`           | Start a day: code file, input, puzzle link. Today by default, waits for 06:00 |
| `just read [day]`          | Read the puzzle in the terminal                                               |
| `just run [day]`           | Solve and compare with the accepted answers: ✓ same, ✗ different, · unknown   |
| `just submit <day> <part>` | Send an answer to AoC; never sends one AoC already ruled out                  |
| `just test [day]`          | Run the example tests                                                         |
| `just watch [day]`         | Re-run the example tests on every save                                        |
| `just time [day]`          | Benchmark; with all days, update the progress table above                     |
| `just lint`                | Format everything, then lint                                                  |
| `just check`               | Everything CI checks, plus the real answers                                   |

## Layout

- `crates/solutions`: one file per day in `src/days/`, and the toolkit in `src/kit/`: `Grid`, `Point` and `Direction`, and `numbers` / `all_numbers` to pull the numbers out of a line.
- `crates/aoc`: the tool behind `just`. It talks to adventofcode.com and solves, checks and times the days.
- `data/`: inputs, puzzle text and answers. Never committed, as AoC asks.

## Toolbox

Crates to reach for, added with `cargo add --package solutions <crate>` the day a puzzle needs one:

| Need                       | Crate                                                                                               |
| -------------------------- | --------------------------------------------------------------------------------------------------- |
| Iterator tools             | [itertools](https://crates.io/crates/itertools)                                                     |
| Fast `HashMap` / `HashSet` | [rustc-hash](https://crates.io/crates/rustc-hash)                                                   |
| BFS, Dijkstra, A*          | [pathfinding](https://crates.io/crates/pathfinding)                                                 |
| Parallel loops             | [rayon](https://crates.io/crates/rayon)                                                             |
| gcd and lcm                | [num-integer](https://crates.io/crates/num-integer)                                                 |
| Linear programs            | [good_lp](https://crates.io/crates/good_lp) with `default-features = false, features = ["microlp"]` |
| Parsing                    | [winnow](https://crates.io/crates/winnow)                                                           |

## Automation

This repository follows the [automation guidelines](https://www.reddit.com/r/adventofcode/wiki/faqs/automation) of the r/adventofcode wiki. `crates/aoc/src/client.rs`:

- sends at most one request a second, and reads a puzzle page again only while a day is unsolved: at most every 15 minutes, and once after an accepted answer
- downloads each input once and keeps it in `data/`
- sets the User-Agent to `github.com/roman-16/aoc-2026 by roman@lerchster.dev`
