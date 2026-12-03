use anyhow::{Error, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

use crate::utils::grid::{Grid, Position};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tile {
    Ground,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            _ => bail!("Invalid tile: {value}")
        }
    }
}

type Input = Grid<Tile>;

#[aoc_generator(day3)]
fn parse(input: &str) -> Result<Input> {
    Grid::parse(input)
}

#[aoc(day3, part1)]
fn part1(input: &Input) -> usize {
    input
        .positions()
        .into_iter()
        .array_combinations::<2>()
        .filter(|[a, b]| a.0 != b.0 && a.1 != b.1)
        .filter(|[a, b]| a.0.abs_diff(b.0) == a.1.abs_diff(b.1))
        .filter(|[a, b]| {
            let c = Position(a.0, b.1);
            let d = Position(b.0, a.1);
            [a, b, &c, &d]
                .into_iter()
                .all(|p| input.get(p) == Some(&Tile::Tree))
        })
        .count() / 2
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE_01: &str = indoc! {"
        #...#
        .....
        .....
        .....
        #...#
    "};

    const EXAMPLE_02: &str = indoc! {"
        .#..#
        .....
        .....
        .#..#
        .....
    "};

    const EXAMPLE_03: &str = indoc! {"
        .....
        .....
        .##..
        .##..
        .....
    "};

    const EXAMPLE_04: &str = indoc! {"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "};

    const EXAMPLE_05: &str = indoc! {"
        #..#
        .##.
        .##.
        #..#
    "};

    const EXAMPLE_06: &str = indoc! {"
        #...#
        .....
        ..#.#
        .....
        #.#.#
    "};

    const EXAMPLE_07: &str = indoc! {"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "};

    const EXAMPLE_08: &str = indoc! {"
        .##..
        .##.#
        .....
        #.##.
        ..##.
    "};

    const EXAMPLE_09: &str = indoc! {"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    "};

    const EXAMPLE_10: &str = indoc! {"
        #####
        #####
        #####
        #####
        #####
    "};

    #[test]
    fn part1_example1() {
        assert_eq!(1, part1(&parse(EXAMPLE_01).unwrap()));
    }

    #[test]
    fn part1_example2() {
        assert_eq!(1, part1(&parse(EXAMPLE_02).unwrap()));
    }

    #[test]
    fn part1_example3() {
        assert_eq!(1, part1(&parse(EXAMPLE_03).unwrap()));
    }

    #[test]
    fn part1_example4() {
        assert_eq!(1, part1(&parse(EXAMPLE_04).unwrap()));
    }

    #[test]
    fn part1_example5() {
        assert_eq!(2, part1(&parse(EXAMPLE_05).unwrap()));
    }

    #[test]
    fn part1_example6() {
        assert_eq!(2, part1(&parse(EXAMPLE_06).unwrap()));
    }

    #[test]
    fn part1_example7() {
        assert_eq!(2, part1(&parse(EXAMPLE_07).unwrap()));
    }

    #[test]
    fn part1_example8() {
        assert_eq!(2, part1(&parse(EXAMPLE_08).unwrap()));
    }

    #[test]
    fn part1_example9() {
        assert_eq!(5, part1(&parse(EXAMPLE_09).unwrap()));
    }

    #[test]
    fn part1_example10() {
        assert_eq!(30, part1(&parse(EXAMPLE_10).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(275, part1(&parse(include_str!("../input/2026/day3.txt")).unwrap()));
    }
}
