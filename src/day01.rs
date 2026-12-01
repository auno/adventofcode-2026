use anyhow::Result;
use aoc_runner_derive::{aoc, aoc_generator};

type Input = ();

#[aoc_generator(dayX)]
fn parse(input: &str) -> Result<Input> {
    unimplemented!()
}

#[aoc(dayX, part1)]
fn part1(input: &Input) -> usize {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE1: &str = indoc! {"
        XXX
        XXX
        XXX
    "};

    #[test]
    fn part1_example1() {
        assert_eq!(0, part1(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(0, part1(&parse(include_str!("../input/2025/dayX.txt")).unwrap()));
    }
}
