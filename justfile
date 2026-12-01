aoc := "cargo run --quiet --release --package aoc --"

[private]
default:
    @just --list --unsorted

[doc("Start a day: code file, input, puzzle link")]
[group("day")]
[no-exit-message]
new day="today":
    @{{ aoc }} new {{ day }}

[doc("Read the puzzle in the terminal")]
[group("day")]
[no-exit-message]
read day="today":
    @{{ aoc }} read {{ day }}

[doc("Solve and compare with your accepted answers")]
[group("day")]
[no-exit-message]
run day="all":
    @{{ aoc }} run {{ day }}

[doc("Send an answer to AoC")]
[group("day")]
[no-exit-message]
submit day part:
    @{{ aoc }} submit {{ day }} {{ part }}

[doc("Run the example tests")]
[group("day")]
test day="all":
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "{{ day }}" = all ]; then
        cargo test --quiet --workspace
    else
        cargo test --quiet --package solutions "days::day$(printf %02d "{{ day }}")::"
    fi

[doc("Re-run the example tests on every save")]
[group("day")]
watch day="all":
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "{{ day }}" = all ]; then
        bacon test -- --workspace
    else
        bacon test -- --package solutions "days::day$(printf %02d "{{ day }}")::"
    fi

[doc("Everything CI checks, plus your real answers")]
[group("repo")]
check: lint test
    {{ aoc }} run

[doc("Format everything, then lint")]
[group("repo")]
lint:
    cargo fmt --all
    dprint fmt
    cargo clippy --quiet --workspace --all-targets -- --deny warnings
    typos
    actionlint

[doc("Benchmark; with all days, update the README table")]
[group("repo")]
[no-exit-message]
time day="all":
    @{{ aoc }} time {{ day }}
    @dprint fmt README.md
