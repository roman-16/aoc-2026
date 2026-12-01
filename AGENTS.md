# Agent guidelines

- **Gates**: `just lint`, then `just test`. `just check` also compares every day with its accepted answer and needs `AOC_SESSION` in `.env`.
- **After a push**: watch the CI run of the pushed commit until it ends, and fix what fails: `gh run watch "$(gh run list --commit "$(git rev-parse HEAD)" --json databaseId --jq '.[0].databaseId')" --exit-status --compact`. The run appears a few seconds after the push.
- **Data**: inputs, puzzle text and answers live only in the gitignored `data/`, because AoC asks that they never be published. A puzzle's example inside a day's tests is fine.
- **AoC's servers**: every request goes through `crates/aoc/src/client.rs`, which keeps AoC's automation rules: the User-Agent names the maintainer, an input is fetched once, a puzzle page is re-read only while a day is unsolved, at most every 15 minutes and once after an accepted answer.
- **Panics**: solutions may `unwrap`, `expect`, index and panic, because AoC's input is always well-formed; `crates/aoc` may not, and its lints hold it to that.
- **Day list**: `just new` rewrites the `days!` list in `crates/solutions/src/days.rs`, one entry per line in the form `3 => day03 { part1, part2 },`.
- **Benchmarks**: `just time` measures each part as the median of about a second of runs (`crates/aoc/src/solve.rs`) and writes the README's progress table from it.
