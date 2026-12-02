use anyhow::{Error, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(Clone, Copy)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl TryFrom<char> for Waypoint {
    type Error = Error;

    fn try_from(value: char) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => bail!("Invalid waypoint: {value}"),
        }
    }
}

impl From<Waypoint> for usize {
    fn from(value: Waypoint) -> Self {
        match value {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }
}

impl From<&Waypoint> for usize {
    fn from(value: &Waypoint) -> Self {
        Self::from(*value)
    }
}

type Input = Vec<Waypoint>;

#[aoc_generator(day2)]
fn parse(input: &str) -> Result<Input> {
    input
        .trim()
        .chars()
        .map(Waypoint::try_from)
        .try_collect()
}

#[aoc(day2, part1)]
fn part1(input: &Input) -> usize {
    input
        .iter()
        .map(usize::from)
        .fold(0usize, |distance, waypoint| {
            let position = distance.rem_euclid(6);
            let steps = (waypoint + 6 - position).rem_euclid(6);

            if steps == 0 {
                distance + 6
            } else {
                distance + steps
            }
        })
}

#[aoc(day2, part2)]
fn part2(input: &Input) -> usize {
    let mut counts = input
        .iter()
        .map(usize::from)
        .counts();

    let mut distance = 0;

    while let Some((steps, waypoint)) = (1..=6usize)
        .rev()
        .map(|steps| (steps, (distance + steps).rem_euclid(6)))
        .find(|(_, waypoint)| counts.get(waypoint).copied().unwrap_or_default() > 0)
    {
        distance += steps;
        *counts.entry(waypoint).or_default() -= 1;
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        assert_eq!(16, part1(&parse("obbvb").unwrap()));
    }

    #[test]
    fn part1_example2() {
        assert_eq!(11, part1(&parse("roygbv").unwrap()));
    }

    #[test]
    fn part1_example3() {
        assert_eq!(30, part1(&parse("vbgyor").unwrap()));
    }

    #[test]
    fn part1_example4() {
        assert_eq!(35, part1(&parse("vvvvvv").unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(3880, part1(&parse(include_str!("../input/2026/day2.txt")).unwrap()));
    }

    #[test]
    fn part2_example1() {
        assert_eq!(32, part2(&parse("rybryb").unwrap()));
    }

    #[test]
    fn part2_example2() {
        assert_eq!(33, part2(&parse("vrvbvg").unwrap()));
    }

    #[test]
    fn part2_example3() {
        assert_eq!(55, part2(&parse("groovyyoyo").unwrap()));
    }

    #[test]
    fn part2_example4() {
        assert_eq!(103, part2(&parse("roygbvroygbvroygbv").unwrap()));
    }

    #[test]
    fn part2_input() {
        assert_eq!(6391, part2(&parse(include_str!("../input/2026/day2.txt")).unwrap()));
    }
}
