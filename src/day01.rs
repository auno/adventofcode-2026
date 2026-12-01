use anyhow::{Context, Result};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

type Input = Vec<u32>;

#[aoc_generator(day1)]
fn parse(input: &str) -> Result<Input> {
    input
        .lines()
        .map(|line| line.parse().with_context(|| format!("Invalid container ID: {line}")))
        .try_collect()
}

#[aoc(day1, part1)]
fn part1(input: &Input) -> u32 {
    input
        .iter()
        .counts()
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .rev()
        .take(3)
        .map(|(id, _)| *id)
        .product()
}

#[aoc(day1, part2)]
fn part2(input: &Input) -> u32 {
    input
        .iter()
        .counts()
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .take(3)
        .map(|(id, _)| *id)
        .product()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE1: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn part1_example1() {
        assert_eq!(186276, part1(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(126865256, part1(&parse(include_str!("../input/2026/day1.txt")).unwrap()));
    }

    #[test]
    fn part2_example1() {
        assert_eq!(193050, part2(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part2_input() {
        assert_eq!(22929900, part2(&parse(include_str!("../input/2026/day1.txt")).unwrap()));
    }
}
