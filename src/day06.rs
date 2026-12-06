use std::collections::VecDeque;

use anyhow::{Context, Error, Result};
use aoc_runner_derive::{aoc, aoc_generator};
use hashbrown::{HashMap, HashSet};
use itertools::Itertools;

use crate::utils::path_finding::distances;

type Input = HashMap<u32, HashSet<u32>>;

#[aoc_generator(day6)]
fn parse(input: &str) -> Result<Input> {
    input
        .lines()
        .map(|line| {
            let mut connections = line.split(&[',', '-'])
                .map(|light| light.parse::<u32>())
                .try_collect::<_, VecDeque<_>, _>()?;
            let a = connections.pop_front().with_context(|| format!("Invalid input line: {line}"))?;
            Ok::<_, Error>(connections.into_iter().map(move |b| (a, b)))
        })
        .flatten_ok()
        .try_fold(HashMap::new(), |mut acc: HashMap<_, HashSet<_>>, curr| {
            let (a, b) = curr?;

            acc.entry(a).or_default().insert(b);
            acc.entry(b).or_default().insert(a);

            Ok(acc)
        })
}

#[aoc(day6, part1)]
fn part1(input: &Input) -> Option<u32> {
    let interior_lights = input
        .into_iter()
        .filter(|(_, connections)| connections.len() == 4)
        .map(|(light, _)| *light)
        .collect_vec();

    let edge_lights = input
        .into_iter()
        .filter(|(_, connections)| connections.len() == 3)
        .map(|(light, _)| *light)
        .collect_vec();

    let distance_to_light = distances(&edge_lights, |light, _| {
        input
            .get(light)
            .into_iter()
            .flatten()
            .map(|neighbor| (*neighbor, 1))
            .collect()
    });

    distance_to_light
        .into_iter()
        .filter(|(light, _)| interior_lights.contains(light))
        .max_by_key(|(_, d)| *d)
        .map(|(l, _)| l)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE1: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test]
    fn part1_example1() {
        assert_eq!(Some(6), part1(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(Some(972), part1(&parse(include_str!("../input/2026/day6.txt")).unwrap()));
    }
}
