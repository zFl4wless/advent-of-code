# Advent of Code 2026

A standalone Rust 2024 project with no third-party dependencies. Run these commands from `2026/` with a current stable Rust toolchain.

```sh
cargo run -- 1                     # Run both implemented parts of day 1
cargo run -- 1 --part 2            # Run part 2 only
cargo run -- 1 --example           # Read the local example input
cargo run -- all                   # Run every implemented day in registry order
cargo run -- all --part 1 --example
cargo test
```

Save UTF-8 input as `inputs/day01.txt` and example input as `examples/day01.txt`. Create the directories as needed. Use the same two-digit day number for other days. Paths are relative to the Cargo project, and both directories are ignored by Git. Keep committed test fixtures in the test module or under `tests/fixtures/` and use original, synthetic data.

The runner skips unimplemented parts. If an input file is missing, it reports the path, continues with other selected days, and exits with an error.

## Add a solution

1. Use [day 1](src/days/day01.rs) as the template for a new module in `src/days/`.
2. Write each part as a function taking `&str` and returning its answer as `String`. Set the matching field on `DAY` to `Some(part1)` or `Some(part2)` when ready.
3. Declare the module and add its `DAY` to the [registry](src/days/mod.rs) in day order.
4. Add unit tests to the day module and run `cargo test`.
