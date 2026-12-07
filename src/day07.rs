use anyhow::{Context, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};
use hashbrown::HashMap;
use sscanf::sscanf;

type Point = (isize, isize);

#[derive(Clone, Copy)]
enum Location {
    Absolute(Point),
    Relative(Point, usize),
    Between(usize, usize),
}

type Input = (Vec<Option<Location>>, usize);

#[aoc_generator(day7)]
fn parse(input: &str) -> Result<Input> {
    let mut translations: HashMap<&str, usize> = HashMap::new();
    let mut locations = vec![];

    fn get_translation<'a>(
        translations: &mut HashMap<&'a str, usize>,
        locations: &mut Vec<Option<Location>>,
        node_name: &'a str,
    ) -> usize {
        if let Some(translation) = translations.get(node_name) {
            return *translation;
        }

        let translation = locations.len();
        translations.insert(node_name, translation);
        locations.push(None);

        translation
    }

    for line in input.lines() {
        if let Some((node, x, y)) = sscanf!(line, "{&str} is at {isize},{isize}") {
            let node = get_translation(&mut translations, &mut locations, node);
            let location = Location::Absolute((x, y));
            locations[node] = Some(location);
            continue;
        }

        if let Some((node_a, x, y, node_b)) = sscanf!(line, "{&str} is {isize},{isize} from {&str}") {
            let node_a = get_translation(&mut translations, &mut locations, node_a);
            let node_b = get_translation(&mut translations, &mut locations, node_b);
            let location = Location::Relative((x, y), node_b);
            locations[node_a] = Some(location);
            continue;
        }

        if let Some((node_a, node_b, node_c)) = sscanf!(line, "{&str} is between {&str} and {&str}") {
            let node_a = get_translation(&mut translations, &mut locations, node_a);
            let node_b = get_translation(&mut translations, &mut locations, node_b);
            let node_c = get_translation(&mut translations, &mut locations, node_c);
            let location = Location::Between(node_b, node_c);
            locations[node_a] = Some(location);
            continue;
        }

        bail!("Unrecognized input: {line}");
    }

    let shovel = translations.get("SHOVEL").with_context(|| "SHOVEL missing")?;

    Ok((locations, *shovel))
}

#[aoc(day7, part1)]
fn part1(input: &Input) -> Option<String> {
    let (locations, shovel) = input;
    let mut cache = vec![None::<Point>; locations.len()];

    fn get_location(
        cache: &mut Vec<Option<Point>>,
        locations: &Vec<Option<Location>>,
        node: usize,
    ) -> Option<Point> {
        if let Some(p) = cache[node] {
            return Some(p);
        }

        let location = match locations.get(node)? {
            None => return None,
            Some(Location::Absolute(a)) => *a,
            Some(Location::Relative(diff, a)) => {
                let a = get_location(cache, locations, *a)?;

                (a.0 + diff.0, a.1 + diff.1)
            },
            Some(Location::Between(a, b)) => {
                let a = get_location(cache, locations, *a)?;
                let b = get_location(cache, locations, *b)?;

                (a.0 + (b.0 - a.0) / 2, a.1 + (b.1 - a.1) / 2)
            },
        };

        cache[node] = Some(location);
        Some(location)
    }

    let location = get_location(&mut cache, locations, *shovel)?;
    Some(format!("{},{}", location.0, location.1))
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE1: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};

    #[test]
    fn part1_example1() {
        assert_eq!(Some("10185,13797".to_string()), part1(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(Some("19385,14297".to_string()), part1(&parse(include_str!("../input/2026/day7.txt")).unwrap()));
    }
}
