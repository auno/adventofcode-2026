use anyhow::{Context, Result};
use aoc_runner_derive::{aoc, aoc_generator};

type Input = (String, usize, usize);

#[aoc_generator(day8)]
fn parse(input: &str) -> Result<Input> {
    let mut lines = input.lines();
    let (_, seed) = lines.next().context("Missing seed line")?.split_once(": ").context("Invalid seed line")?;
    let (_, start) = lines.next().context("Missing start line")?.split_once(": ").context("Invalid start line")?;
    let (_, length) = lines.next().context("Missing length line")?.split_once(": ").context("Invalid length line")?;

    Ok((seed.to_string(), start.parse()?, length.parse()?))
}

#[aoc(day8, part1)]
fn part1(input: &Input) -> String {
    let (seed, start, length) = input.clone();

    let mut sequence = seed;
    let start = start - 1;
    let end = start + length;

    for i in 1.. {
        let s = i - 1;
        let e = s + i;
        let subsequence = &sequence[s..e].chars().rev().collect::<String>();
        sequence.push_str(subsequence);

        if sequence.len() >= end {
            return sequence[start..end].to_string();
        }
    }

    unreachable!()
}

#[aoc(day8, part2)]
fn part2(input: &Input) -> String {
    let (seed, start, length) = input.clone();

    let start = start - 1 + 100000000000000;
    let end = start + length;

    let mut step_lengths = vec![seed.len()];

    for j in 1.. {
        if step_lengths[step_lengths.len()-1] > start { break }
        step_lengths.push(step_lengths[j-1]+j);
    }

    let step = step_lengths.len() - 1;
    let step_offset = step_lengths[step_lengths.len()-1] - end;
    let step_source_offset = step + step_offset - 1;

    let mut sequence = seed.clone();

    for i in 1.. {
        let s = i - 1;
        let e = s + i;
        let subsequence = &sequence[s..e].chars().rev().collect::<String>();
        sequence.push_str(subsequence);

        if sequence.len() >= (step_source_offset + length) {
            return sequence[step_source_offset..(step_source_offset + length)].chars().rev().collect::<String>();
        }
    }

    unreachable!()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE1: &str = indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
    "};

    #[test]
    fn part1_example1() {
        assert_eq!("dceacbed", part1(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!("sdpbwhcbpghcssbw", part1(&parse(include_str!("../input/2026/day8.txt")).unwrap()));
    }

    #[test]
    fn part2_example1() {
        assert_eq!("edebcaac", part2(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part2_input() {
        assert_eq!("dppcsdpghwbsdpgc", part2(&parse(include_str!("../input/2026/day8.txt")).unwrap()));
    }
}
