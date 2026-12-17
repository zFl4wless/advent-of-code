# 🎄 Advent of Code

My December puzzle solutions in TypeScript, PHP, and Rust. Each year runs on its own.

## The calendar

| Year | Stack | Recorded stars | In the repo |
| :--- | :--- | :--- | :--- |
| [**2026**](2026/) | Rust · Cargo | — | Runner and day template |
| [**2025**](2025/) | PHP · Composer | ⭐ **14 / 24** | Both parts of days 1–7 |
| [**2023**](2023/) | TypeScript · Node.js | — | Both parts of days 1–2 |
| [**2022**](2022/) | TypeScript · Deno | ⭐ **22 / 50** | Both parts of days 1–13, plus day 14 part 1 |

_Star counts come from the original year READMEs. A dash means no count was recorded._

## Run a year

Start in the year’s directory and save your puzzle input at the path shown below.

<details>
<summary><strong>2026</strong> · Rust</summary>

Save `inputs/day01.txt` for day 1 or `examples/day01.txt` for `--example`. The runner skips parts until you implement them.

```sh
cargo run -- 1
cargo run -- all
cargo test
```

See the [2026 guide](2026/README.md) for adding days and choosing a part.

</details>

<details>
<summary><strong>2025</strong> · PHP</summary>

Save `src/Day01/input.txt` for day 1. Use `src/Day01/example.txt` for example mode.

```sh
composer install
php run.php 1
php run.php 1 -e
```

See the [2025 guide](2025/README.md) for requirements and additional commands.

</details>

<details>
<summary><strong>2023</strong> · TypeScript</summary>

Save `src/day_01/input.txt` for day 1, then choose a day at the prompt.

```sh
npm ci
npm start
```

</details>

<details>
<summary><strong>2022</strong> · TypeScript</summary>

Save `day_01/input.txt` for day 1, then choose a day at the prompt. Include the crate drawing in the day 5 input.

```sh
deno run --allow-read=. mod.ts
```

</details>

Keep puzzle inputs and copies of puzzle text local. [Advent of Code FAQ](https://adventofcode.com/about)
