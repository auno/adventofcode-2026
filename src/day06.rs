use std::collections::VecDeque;

use anyhow::{Context, Error, Result};
use aoc_runner_derive::{aoc, aoc_generator};
use hashbrown::{HashMap, HashSet};
use itertools::Itertools;

use crate::utils::path_finding::distances;

type Input = HashMap<u32, HashSet<u32>>;
type Point = (isize, isize);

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

static TRANSFORMS: [fn(Point, isize) -> Point; 8] = [
    |(i, j), _| (i, j),
    |(i, j), size| (j, size - 1 - i),
    |(i, j), size| (size - 1 - i, size - 1 - j),
    |(i, j), size| (size - 1 - j, i),
    |(i, j), size| (i, size - 1 - j),
    |(i, j), size| (size - 1 - j, size - 1 - i),
    |(i, j), size| (size - 1 - i, j),
    |(i, j), _| (j, i),
];

fn part2_impl(connections: &Input, given: [Point; 3], target: u32) -> Option<String> {
    let size = connections.len().isqrt();

    let mut previous_line = vec![0u32; size];
    let mut current_line = vec![0u32; size];
    let mut map = HashMap::new();

    for i in 0..size {
        for j in 0..size {
            let light = match (i, j) {
                (0, 0) => connections
                    .into_iter()
                    .find(|(candidate, cs)| !map.contains_key(*candidate) && cs.len() == 2)
                    .map(|(l, _)| l)?,
                (_, 0) => connections
                    .get(&previous_line[0])?
                    .into_iter()
                    .find(|candidate| !map.contains_key(*candidate) && connections.get(*candidate).map_or_default(|cs| cs.len() <= 3))?,
                (0, _) => connections
                    .get(&current_line[j - 1])?
                    .into_iter()
                    .find(|candidate| !map.contains_key(*candidate) && connections.get(*candidate).map_or_default(|cs| cs.len() <= 3))?,
                (_, _) => connections
                    .get(&current_line[j - 1])?
                    .intersection(connections.get(&previous_line[j])?).find(|candidate| !map.contains_key(*candidate))?,
            };

            map.insert(*light, (i as isize, j as isize));
            current_line[j] = *light;
        }

        previous_line = current_line;
        current_line = vec![0u32; size];
    }

    let found = [
        map.get(&1)?,
        map.get(&2)?,
        map.get(&3)?,
    ];

    let (transform, (i_diff, j_diff)) = TRANSFORMS
        .into_iter()
        .find_map(|transform| {
            found
                .into_iter()
                .map(|coords| transform(*coords, size as isize))
                .zip(given)
                .map(|((ai, aj), (bi, bj))| (bi - ai, bj - aj))
                .all_equal_value()
                .ok()
                .map(|diff| (transform, diff))
        })?;

    let (i, j) = transform(*map.get(&target)?, size as isize);

    Some(format!("{},{}", i_diff + i, j_diff + j))
}

#[aoc(day6, part2)]
fn part2(input: &Input) -> Option<String> {
    part2_impl(input, [(47, 30), (29, 59), (56, 35)], 2026)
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

    #[test]
    fn part2_example1() {
        assert_eq!(Some("12,22".to_string()), part2_impl(&parse(EXAMPLE1).unwrap(), [(11,20), (10,22), (12,20)], 7));
    }

    #[test]
    fn part2_input() {
        assert_eq!(Some("36,53".to_string()), part2(&parse(include_str!("../input/2026/day6.txt")).unwrap()));
    }
}
