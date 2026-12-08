mod days;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use days::{DAYS, Day};

const USAGE: &str = "Usage: cargo run -- <DAY|all> [--part <1|2>] [--example]";

#[derive(Debug, PartialEq, Eq)]
struct Options {
    day: Option<u8>,
    part: Option<u8>,
    example: bool,
}

impl Options {
    fn parse(selection: &str, mut flags: &[&str]) -> Result<Self, String> {
        let day = match selection {
            "all" => None,
            day => Some(
                day.parse::<u8>()
                    .ok()
                    .filter(|number| *number > 0)
                    .ok_or_else(|| {
                        format!("Expected a positive day number or 'all', got {day:?}.")
                    })?,
            ),
        };

        let mut options = Self {
            day,
            part: None,
            example: false,
        };

        while let Some((flag, rest)) = flags.split_first() {
            flags = match (*flag, rest) {
                ("--example", _) if !options.example => {
                    options.example = true;
                    rest
                }
                ("--part", [part @ ("1" | "2"), remaining @ ..]) if options.part.is_none() => {
                    options.part = Some(if *part == "1" { 1 } else { 2 });
                    remaining
                }
                ("--part", _) => return Err("Use --part once, followed by 1 or 2.".into()),
                _ => return Err(format!("Unexpected argument {flag:?}.")),
            };
        }

        Ok(options)
    }

    fn input_path(&self, root: &Path, day: u8) -> PathBuf {
        let directory = if self.example { "examples" } else { "inputs" };
        root.join(directory).join(format!("day{day:02}.txt"))
    }
}

fn run_day(day: &Day, options: &Options, root: &Path, out: &mut impl Write) -> io::Result<bool> {
    let mut solvers = [(1, day.part1), (2, day.part2)]
        .into_iter()
        .filter(|(part, _)| options.part.is_none_or(|selected| selected == *part))
        .filter_map(|(part, solver)| solver.map(|solve| (part, solve)))
        .peekable();

    if solvers.peek().is_none() {
        return Ok(false);
    }

    let path = options.input_path(root, day.number);
    let input = fs::read_to_string(&path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;

    for (part, solve) in solvers {
        writeln!(out, "Day {:02}, part {part}: {}", day.number, solve(&input))?;
    }
    Ok(true)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let options = match args.as_slice() {
        [] | ["--help" | "-h"] => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [selection, flags @ ..] => match Options::parse(selection, flags) {
            Ok(options) => options,
            Err(error) => {
                eprintln!("{error}\n{USAGE}");
                return ExitCode::from(2);
            }
        },
    };

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = io::stdout().lock();
    let mut ran = false;
    let mut failed = false;
    for day in DAYS
        .iter()
        .filter(|day| options.day.is_none_or(|number| day.number == number))
    {
        match run_day(day, &options, root, &mut out) {
            Ok(did_run) => ran |= did_run,
            Err(error) => {
                eprintln!("Day {:02}: {error}", day.number);
                failed = true;
            }
        }
    }

    if failed {
        return ExitCode::FAILURE;
    }
    if !ran {
        match options.day {
            Some(day) => println!("Day {day:02} has no implemented parts for this selection."),
            None => println!("No implemented parts for this selection."),
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_day_part_and_input_mode() {
        assert_eq!(
            Options::parse("02", &["--example", "--part", "2"]),
            Ok(Options {
                day: Some(2),
                part: Some(2),
                example: true,
            }),
        );
        assert_eq!(Options::parse("all", &[]).unwrap().day, None);
        assert!(Options::parse("0", &[]).is_err());
        assert!(Options::parse("1", &["--part"]).is_err());
        assert!(Options::parse("1", &["--part", "3"]).is_err());
        assert!(Options::parse("1", &["--part", "1", "--part", "2"]).is_err());
    }

    #[test]
    fn reads_example_and_runs_requested_parts() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let day = Day {
            number: 2,
            part1: Some(|input| input.trim().to_owned()),
            part2: Some(|input| input.trim().to_uppercase()),
        };
        let mut out = Vec::new();
        let options = Options::parse("all", &["--example"]).unwrap();
        assert!(run_day(&day, &options, &root, &mut out).unwrap());
        assert_eq!(out, b"Day 02, part 1: sample\nDay 02, part 2: SAMPLE\n");

        out.clear();
        let options = Options::parse("2", &["--part", "2", "--example"]).unwrap();
        assert!(run_day(&day, &options, &root, &mut out).unwrap());
        assert_eq!(out, b"Day 02, part 2: SAMPLE\n");

        let options = Options::parse("2", &[]).unwrap();
        let error = run_day(&day, &options, &root, &mut out).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        let expected = root.join("inputs").join("day02.txt");
        assert!(error.to_string().contains(expected.to_str().unwrap()));
    }

    #[test]
    fn skips_unimplemented_parts_without_opening_input() {
        let options = Options::parse("1", &["--part", "1"]).unwrap();
        let day = Day {
            number: 1,
            part1: None,
            part2: Some(|_| panic!("part 2 was not selected")),
        };
        let mut out = Vec::new();
        assert!(!run_day(&day, &options, Path::new("missing"), &mut out).unwrap());
        assert!(out.is_empty());
    }
}
