mod day01;

pub type Solver = fn(&str) -> String;

pub struct Day {
    pub number: u8,
    pub part1: Option<Solver>,
    pub part2: Option<Solver>,
}

pub const DAYS: &[Day] = &[day01::DAY];
