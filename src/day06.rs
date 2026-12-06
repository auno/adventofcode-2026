use std::collections::VecDeque;

use anyhow::{Context, Error, Result};
use aoc_runner_derive::{aoc, aoc_generator};
use hashbrown::{HashMap, HashSet};
use itertools::Itertools;

type Input = HashMap<u32, HashSet<u32>>;
type Point = (isize, isize);
type PointMap = Vec<Vec<u32>>;
type InversePointMap = HashMap<u32, Point>;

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

fn map_connections(connections: &HashMap<u32, HashSet<u32>>) -> Option<(PointMap, InversePointMap, isize)> {
    let size = connections.len().isqrt();
    let mut map = vec![vec![0; size]; size];
    let mut inverse_map = HashMap::new();

    for i in 0..size {
        for j in 0..size {
            let light = match (i, j) {
                (0, 0) => connections
                    .into_iter()
                    .find(|(candidate, cs)| !inverse_map.contains_key(*candidate) && cs.len() == 2)
                    .map(|(l, _)| l)?,
                (_, 0) => connections
                    .get(&map[i-1][0])?
                    .into_iter()
                    .find(|candidate| !inverse_map.contains_key(*candidate) && connections.get(*candidate).map_or_default(|cs| cs.len() <= 3))?,
                (0, _) => connections
                    .get(&map[i][j - 1])?
                    .into_iter()
                    .find(|candidate| !inverse_map.contains_key(*candidate) && connections.get(*candidate).map_or_default(|cs| cs.len() <= 3))?,
                (_, _) => connections
                    .get(&map[i][j - 1])?
                    .intersection(connections.get(&map[i-1][j])?).find(|candidate| !inverse_map.contains_key(*candidate))?,
            };

            map[i][j] = *light;
            inverse_map.insert(*light, (i as isize, j as isize));
        }
    }

    Some((map, inverse_map, size as isize))
}

#[aoc(day6, part1)]
fn part1(input: &Input) -> Option<u32> {
    let size = input.len().isqrt();
    let (map, _, _) = map_connections(input)?;

    Some(map[size / 2][size / 2])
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
    let (_, inverse_map, size) = map_connections(connections)?;

    let found = [
        inverse_map.get(&1)?,
        inverse_map.get(&2)?,
        inverse_map.get(&3)?,
    ];

    let (transform, (i_diff, j_diff)) = TRANSFORMS
        .into_iter()
        .find_map(|transform| {
            found
                .into_iter()
                .map(|coords| transform(*coords, size))
                .zip(given)
                .map(|((ai, aj), (bi, bj))| (bi - ai, bj - aj))
                .all_equal_value()
                .ok()
                .map(|diff| (transform, diff))
        })?;

    let (i, j) = transform(*inverse_map.get(&target)?, size);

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
