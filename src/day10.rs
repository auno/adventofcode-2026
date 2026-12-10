use anyhow::{Context, Error, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

use crate::utils::{grid::{Direction, Grid, Position}, path_finding::distance_to_target};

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
}
