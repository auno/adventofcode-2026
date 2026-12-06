use std::{collections::VecDeque, str::FromStr};

use anyhow::{Error, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

use crate::utils::{path_finding::reachable};

fn to_digits(value: u32, radix: u32) -> VecDeque<u32> {
    let mut value = value;
    let mut digits = VecDeque::new();

    loop {
        digits.push_front(value % radix);
        value /= radix;

        if value == 0 {
            break;
        }
    }

    digits
}

fn from_digits(digits: impl IntoIterator<Item = u32>) -> u32 {
    let mut digits = digits.into_iter().peekable();

    if digits.peek().is_none() {
       return 0;
    }

    digits.fold(0, |acc, d| acc * 10 + d)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        if !s.starts_with('[') || !s.ends_with(']') {
            bail!("Invalid button: {s}");
        }

        let s = &s[1..(s.len()-1)];

        if s == "bksp" {
            return Ok(Button::Backspace);
        }

        if s == "oct" {
            return Ok(Button::Octal);
        }

        if let Some((a, b)) = s.split_once("->") {
            return Ok(Button::Replace(a.parse()?, b.parse()?));
        }

        if let Some(tail) = s.strip_prefix("/") {
            return Ok(Button::Divide(tail.parse()?))
        }

        if let Some(tail) = s.strip_prefix("*") {
            return Ok(Button::Multiply(tail.parse()?));
        }

        Ok(Button::Append(s.parse()?))
    }
}

impl Button {
    fn apply(&self, value: u32) -> u32 {
        match self {
            Button::Append(a) => value * 10 + a,
            Button::Multiply(a) => value * a,
            Button::Divide(a) => value / a,
            Button::Replace(a, b) => {
                let new_digits = to_digits(value, 10)
                    .into_iter()
                    .map(|d| {
                        if d == *a {
                            *b
                        } else {
                            d
                        }
                    })
                    .collect_vec();

                from_digits(new_digits)
            },
            Button::Octal => {
                from_digits(to_digits(value, 8))
            },
            Button::Backspace => value / 10,
        }
    }
}

type Input = Vec<Button>;

#[aoc_generator(day5)]
fn parse(input: &str) -> Result<Input> {
    input
        .trim()
        .split_ascii_whitespace()
        .map(&str::parse)
        .try_collect()
}

fn solve(input: &Input, limit: Option<usize>) -> u32 {
    let possible_numbers = reachable(&[0], |num, current_num_buttons| {
        if let Some(limit) = limit && current_num_buttons >= limit {
            return vec![];
        }

        input
            .iter()
            .filter_map(|button| {
                let n = button.apply(*num);

                if n >= 10000 {
                    return None;
                }

                Some((n, 1))
            })
            .collect_vec()
    });

    possible_numbers
        .into_iter()
        .sum()
}

#[aoc(day5, part1)]
fn part1(input: &Input) -> u32 {
    solve(input, Some(3))
}

#[aoc(day5, part2)]
fn part2(input: &Input) -> u32 {
    solve(input, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        assert_eq!(4268, part1(&parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(20946, part1(&parse(include_str!("../input/2026/day5.txt")).unwrap()));
    }

    #[test]
    fn part2_example1() {
        assert_eq!(35332647, part2(&parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap()));
    }

    #[test]
    fn part2_input() {
        assert_eq!(38466243, part2(&parse(include_str!("../input/2026/day5.txt")).unwrap()));
    }
}
