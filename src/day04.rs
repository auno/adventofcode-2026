use anyhow::Result;
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

type Input = Vec<String>;

#[aoc_generator(day4)]
fn parse(input: &str) -> Input {
    input
        .lines()
        .map(&str::to_string)
        .collect_vec()
}

#[aoc(day4, part1)]
fn part1(input: &Input) -> Option<usize> {
    input
        .iter()
        .map(|barcode| {
            (1..=barcode.len()).find(|&len| {
                (0..len).all(|offset| {
                    let unique_chars = barcode
                        .chars()
                        .skip(offset)
                        .step_by(len)
                        .filter(|c| *c != '?')
                        .unique()
                        .count();

                    unique_chars <= 1
                })
            })
        })
        .sum()
}

#[aoc(day4, part2)]
fn part2(input: &Input) -> Option<usize> {
    part1(&vec![input.join("")])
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
        assert_eq!(Some(16), part1(&parse(EXAMPLE1)));
    }

    #[test]
    fn part1_example1_1() {
        assert_eq!(Some(3), part1(&parse(EXAMPLE1.lines().nth(0).unwrap())));
    }

    #[test]
    fn part1_example1_2() {
        assert_eq!(Some(2), part1(&parse(EXAMPLE1.lines().nth(1).unwrap())));
    }

    #[test]
    fn part1_example1_3() {
        assert_eq!(Some(5), part1(&parse(EXAMPLE1.lines().nth(2).unwrap())));
    }

    #[test]
    fn part1_example1_4() {
        assert_eq!(Some(4), part1(&parse(EXAMPLE1.lines().nth(3).unwrap())));
    }

    #[test]
    fn part1_example1_5() {
        assert_eq!(Some(1), part1(&parse(EXAMPLE1.lines().nth(4).unwrap())));
    }

    #[test]
    fn part1_example1_6() {
        assert_eq!(Some(1), part1(&parse(EXAMPLE1.lines().nth(5).unwrap())));
    }

    #[test]
    fn part1_input() {
        assert_eq!(Some(8001), part1(&parse(include_str!("../input/2026/day4.txt"))));
    }

    #[test]
    fn part2_example2() {
        assert_eq!(Some(16), part2(&parse(EXAMPLE2)));
    }

    #[test]
    fn part2_input() {
        assert_eq!(Some(1597), part2(&parse(include_str!("../input/2026/day4.txt"))));
    }
}
