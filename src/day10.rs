use std::{cmp::Reverse, collections::BinaryHeap, hash::Hash};

use anyhow::{Context, Error, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};
use hashbrown::HashMap;
use itertools::Itertools;

use crate::utils::{grid::{Direction, Grid, Position}, path_finding::{distance_to_target, distances}};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(value: char) -> Result<Self> {
        match value {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Crystal),
            'S' => Ok(Tile::Shelter),
            _ => bail!("Invalid Tile: {value}"),
        }
    }
}

type Input = Vec<(Grid<Tile>, Vec<Position>)>;

#[aoc_generator(day10)]
fn parse(input: &str) -> Result<Input> {
    input
        .split("\n\n")
        .map(|region| {
            let (grid, markers) = Grid::parse_with_position_detection(
                region,
                &['@'],
                Some(Tile::Path)
            )?;

            let robot_positions = markers
                .get(&'@')
                .context("No robots found")?
                .clone();

            Ok((grid, robot_positions))
        })
        .try_collect()
}

#[aoc(day10, part1)]
fn part1(input: &Input) -> Option<usize> {
    input
        .iter()
        .map(|(grid, robot_positions)| {
            let neighbors = |cp: &Position, _| {
                [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
                    .into_iter()
                    .filter_map(|d| {
                        let q = cp.step(d);
                        match grid.get(&q)? {
                            Tile::Path | Tile::Shelter => Some((q, 1)),
                            Tile::Crystal => None,
                        }
                    })
                    .collect_vec()
            };

            let is_target = |cp: &Position| {
                grid.get(cp) == Some(&Tile::Shelter)
            };

            robot_positions
                .iter()
                .map(|sp| {
                    distance_to_target(&[*sp], neighbors, is_target)
                })
                .sum::<Option<usize>>()
        })
        .product()
}

fn distance<SearchNode, IsTargetFn, HeuristicFn> (
    sources: &[SearchNode],
    neighbors: impl Fn(&SearchNode, usize) -> Vec<(SearchNode, usize)>,
    is_target: IsTargetFn,
    heuristic: HeuristicFn,
) -> Option<usize> where
    SearchNode: Clone + PartialEq + PartialOrd + Ord + Hash,
    IsTargetFn: Fn(&SearchNode) -> bool + Copy,
    HeuristicFn: Fn(&SearchNode) -> usize,
{
    let mut distances: HashMap<SearchNode, usize> = HashMap::from_iter(
        sources
            .iter()
            .map(|source| (source.clone(), 0))
    );
    let mut queue = BinaryHeap::from_iter(
        sources
            .iter()
            .map(|source| (Reverse(heuristic(source)), 0, source.clone()))
    );

    while let Some((_, distance, current)) = queue.pop() {
        if is_target(&current) {
            return Some(distance)
        }

        for (neighbor, cost) in neighbors(&current, distance) {
            let neighbor_distance = distances
                .entry(neighbor.clone())
                .or_insert(usize::MAX);

            if distance + cost < *neighbor_distance {
                *neighbor_distance = distance + cost;
                queue.push((Reverse(*neighbor_distance + heuristic(&neighbor)), *neighbor_distance, neighbor.clone()));
            }
        }
    }

    None
}

#[aoc(day10, part2)]
fn part2(input: &Input) -> Option<usize> {
    input
        .iter()
        .map(|(grid, robot_positions)| {
            let neighbors = |cp: &Position, _| {
                [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
                    .into_iter()
                    .filter_map(|d| {
                        let q = cp.step(d);
                        match grid.get(&q)? {
                            Tile::Path | Tile::Shelter => Some((q, 1)),
                            Tile::Crystal => None,
                        }
                    })
                    .collect_vec()
            };

            let targets = grid
                .into_iter()
                .filter(|(_, t)| t == &&Tile::Shelter)
                .map(|(p, _)| p)
                .collect_vec();

            let distance_from_target = distances(&targets, neighbors);
            (grid, robot_positions, distance_from_target)
        })
        .map(|(grid, robot_positions, distance_from_target)| {
            distance(
                std::slice::from_ref(robot_positions),
                |current_robot_positions, _| {
                    [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
                        .into_iter()
                        .filter_map(|d| {
                            let neighbor = current_robot_positions
                                .iter()
                                .map(|p| {
                                    let q = p.step(d);
                                    match grid.get(&q).unwrap_or(&Tile::Crystal) {
                                        Tile::Path | Tile::Shelter => q,
                                        Tile::Crystal => *p,
                                    }
                                })
                                .collect_vec();

                            if &neighbor == current_robot_positions {
                                return None;
                            }

                            Some((neighbor, 1))
                        })
                        .collect_vec()
                },
                |current_robot_positions| {
                    current_robot_positions
                        .iter()
                        .all(|p| grid.get(p) == Some(&Tile::Shelter))
                },
                |current_robot_positions| {
                    current_robot_positions
                        .iter()
                        .filter_map(|p| distance_from_target.get(p))
                        .copied()
                        .max()
                        .unwrap_or(usize::MAX)
                }
            )
        })
        .product()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE1: &str = indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################

        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
    "};

    #[test]
    fn part1_example1() {
        assert_eq!(Some(48384), part1(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(Some(29684121600), part1(&parse(include_str!("../input/2026/day10.txt")).unwrap()));
    }

    #[test]
    fn part2_example1() {
        assert_eq!(Some(21 * 16 * 34), part2(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part2_input() {
        assert_eq!(Some(655672320), part2(&parse(include_str!("../input/2026/day10.txt")).unwrap()));
    }
}
