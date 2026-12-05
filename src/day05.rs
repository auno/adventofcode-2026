use std::str::FromStr;

use anyhow::{Error, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::{Itertools, repeat_n};

use crate::utils::path_finding::reachable;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(char, char),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, v: u32) -> u32 {
        match self {
            Button::Append(a) => v * 10 + a,
            Button::Multiply(a) => v * a,
            Button::Divide(a) => v / a,
            Button::Replace(a, b) => {
                v.to_string()
                    .chars()
                    .map(|digit| {
                        if digit == *a {
                            *b
                        } else {
                            digit
                        }
                    })
                    .collect::<String>()
                    .parse()
                    .unwrap()
            },
            Button::Octal => format!("{:o}", v).parse().unwrap(),
            Button::Backspace => v / 10,
        }
    }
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
            let ([a], [b]) = (&a.chars().collect_vec()[..], &b.chars().collect_vec()[..]) else {
                bail!("Invalid replace button: {s}");
            };

            return Ok(Button::Replace(*a, *b));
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

type Input = Vec<Button>;

#[aoc_generator(day5)]
fn parse(input: &str) -> Result<Input> {
    input
        .trim()
        .split_ascii_whitespace()
        .map(&str::parse)
        .try_collect()
}

fn evaluate(button_sequence: Vec<&Button>) -> u32 {
    button_sequence
        .into_iter()
        .fold(0, |acc, button| {
            button.apply(acc)
        })
}

#[aoc(day5, part1)]
fn part1(input: &Input) -> u32 {
    (1..=3)
        .into_iter()
        .flat_map(|len| repeat_n(input.iter(), len).multi_cartesian_product())
        .map(|seq| evaluate(seq))
        .unique()
        .sum()
}

#[aoc(day5, part2)]
fn part2(input: &Input) -> u32 {
    let possible_numbers = reachable(0, |num| {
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
