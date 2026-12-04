use anyhow::Result;
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

use crate::utils::ensure::ensure_ascii;

type Input = Vec<Vec<u8>>;

#[aoc_generator(day4)]
fn parse(input: &str) -> Result<Input> {
    input
        .lines()
        .map(ensure_ascii)
        .map_ok(&str::as_bytes)
        .map_ok(Vec::from)
        .try_collect()
}

fn solve_single(barcode: &[u8]) -> Option<usize> {
    (1..=barcode.len()).find(|&len| {
        (0..len).all(|offset| {
            barcode
                .iter()
                .skip(offset)
                .step_by(len)
                .filter(|c| **c != b'?')
                .all_equal()
        })
    })
}

#[aoc(day4, part1)]
fn part1(input: &Input) -> Option<usize> {
    input
        .iter()
        .map(&Vec::as_slice)
        .map(solve_single)
        .sum()
}

#[aoc(day4, part2)]
fn part2(input: &Input) -> Option<usize> {
    solve_single(&input.concat())
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE1: &str = indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "};

    const EXAMPLE2: &str = indoc! {"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "};

    #[test]
    fn part1_example1() {
        assert_eq!(Some(16), part1(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part1_example1_1() {
        assert_eq!(Some(3), part1(&parse(EXAMPLE1.lines().nth(0).unwrap()).unwrap()));
    }

    #[test]
    fn part1_example1_2() {
        assert_eq!(Some(2), part1(&parse(EXAMPLE1.lines().nth(1).unwrap()).unwrap()));
    }

    #[test]
    fn part1_example1_3() {
        assert_eq!(Some(5), part1(&parse(EXAMPLE1.lines().nth(2).unwrap()).unwrap()));
    }

    #[test]
    fn part1_example1_4() {
        assert_eq!(Some(4), part1(&parse(EXAMPLE1.lines().nth(3).unwrap()).unwrap()));
    }

    #[test]
    fn part1_example1_5() {
        assert_eq!(Some(1), part1(&parse(EXAMPLE1.lines().nth(4).unwrap()).unwrap()));
    }

    #[test]
    fn part1_example1_6() {
        assert_eq!(Some(1), part1(&parse(EXAMPLE1.lines().nth(5).unwrap()).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(Some(8001), part1(&parse(include_str!("../input/2026/day4.txt")).unwrap()));
    }

    #[test]
    fn part2_example2() {
        assert_eq!(Some(16), part2(&parse(EXAMPLE2).unwrap()));
    }

    #[test]
    fn part2_input() {
        assert_eq!(Some(1597), part2(&parse(include_str!("../input/2026/day4.txt")).unwrap()));
    }
}
