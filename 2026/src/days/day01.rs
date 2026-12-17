use super::Day;
use std::collections::HashMap;

pub const DAY: Day = Day {
    number: 1,
    part1: Some(part1),
    part2: Some(part2),
};

fn part1(input: &str) -> String {
    let mut sorted = count_ids(input);

    // Sort by frequency in descending order
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    sorted
        .iter()
        .take(3)
        .map(|(id, _)| *id)
        .product::<u64>()
        .to_string()
}

fn part2(input: &str) -> String {
    let mut sorted = count_ids(input);

    // Sort by frequency in ascending order
    sorted.sort_by(|a, b| a.1.cmp(&b.1));

    sorted
        .iter()
        .take(3)
        .map(|(id, _)| *id)
        .product::<u64>()
        .to_string()
}

fn count_ids(input: &str) -> Vec<(u64, usize)> {
    let mut ids: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        let id = line.parse::<u64>().unwrap();

        *ids.entry(id).or_insert(0) += 1;
    }

    ids.into_iter().collect()
}
