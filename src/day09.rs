use anyhow::{Error, Result, bail};
use aoc_runner_derive::{aoc, aoc_generator};

use crate::utils::grid::{Direction, Grid, Position};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tile {
    Obstruction,
    Damage,
    Vertical,
    Horizontal,
    CornerDownRight,
    CornerDownLeft,
    CornerUpRight,
    CornerUpLeft,
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(value: char) -> Result<Self> {
        match value {
            '#' => Ok(Tile::Obstruction),
            '.' => Ok(Tile::Damage),
            '|' => Ok(Tile::Vertical),
            '-' => Ok(Tile::Horizontal),
            'F' => Ok(Tile::CornerDownRight),
            '7' => Ok(Tile::CornerDownLeft),
            'L' => Ok(Tile::CornerUpRight),
            'J' => Ok(Tile::CornerUpLeft),
            _ => bail!("Invalid Tile: {value}"),
        }
    }
}

impl From<&Tile> for char {
    fn from(value: &Tile) -> Self {
        match value {
            Tile::Obstruction => '#',
            Tile::Damage => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::CornerDownRight => 'F',
            Tile::CornerDownLeft => '7',
            Tile::CornerUpRight => 'L',
            Tile::CornerUpLeft => 'J',
        }
    }
}

type Input = Grid<Tile>;

#[aoc_generator(day9)]
fn parse(input: &str) -> Result<Input> {
    Grid::parse(input)
}

fn compute_updates(grid: &Input) -> Vec<(Position, Tile)> {
    use Tile::*;

    let mut updates = vec![];

    for (p, t) in grid {
        let tu = grid.get(&p.step(Direction::Up)).unwrap_or(&Obstruction);
        let td = grid.get(&p.step(Direction::Down)).unwrap_or(&Obstruction);
        let tl = grid.get(&p.step(Direction::Left)).unwrap_or(&Obstruction);
        let tr = grid.get(&p.step(Direction::Right)).unwrap_or(&Obstruction);

        let update = match (t, tu, td, tl, tr) {
            // Has to be corner – cannot connect anywhere else
            (Damage, Obstruction | Horizontal | CornerUpLeft | CornerUpRight, _, Obstruction | Vertical | CornerUpLeft | CornerDownLeft, _) => CornerDownRight,
            (Damage, Obstruction | Horizontal | CornerUpLeft | CornerUpRight, _, _, Obstruction | Vertical | CornerUpRight | CornerDownRight) => CornerDownLeft,
            (Damage, _, Obstruction | Horizontal | CornerDownLeft | CornerDownRight, Obstruction | Vertical | CornerUpLeft | CornerDownLeft, _) => CornerUpRight,
            (Damage, _, Obstruction | Horizontal | CornerDownLeft | CornerDownRight, _, Obstruction | Vertical | CornerUpRight | CornerDownRight) => CornerUpLeft,

            // Has to be Vertical/Horizontal – cannot connect horizontally/vertically
            (Damage, Obstruction | Horizontal | CornerUpLeft | CornerUpRight, Obstruction | Horizontal | CornerDownLeft | CornerDownRight, _, _) => Horizontal,
            (Damage, _, _, Obstruction | Vertical | CornerUpLeft | CornerDownLeft, Obstruction | Vertical | CornerUpRight | CornerDownRight) => Vertical,

            // Has to be corner – neighboring tiles connect here
            (Damage, Vertical | CornerDownLeft | CornerDownRight, _, Horizontal | CornerUpRight | CornerDownRight, _) => CornerUpLeft,
            (Damage, Vertical | CornerDownLeft | CornerDownRight, _, _, Horizontal | CornerUpLeft | CornerDownLeft) => CornerUpRight,
            (Damage, _, Vertical | CornerUpLeft | CornerUpRight, Horizontal | CornerUpRight | CornerDownRight, _) => CornerDownLeft,
            (Damage, _, Vertical | CornerUpLeft | CornerUpRight, _, Horizontal | CornerUpLeft | CornerDownLeft) => CornerDownRight,

            // Has to be Vertical/Horizontal - neighboring tiles connect here
            (Damage, Vertical | CornerDownLeft | CornerDownRight, Vertical | CornerUpLeft | CornerUpRight, _, _) => Vertical,
            (Damage, _, _, Horizontal | CornerUpRight | CornerDownRight, Horizontal | CornerUpLeft | CornerDownLeft) => Horizontal,
            _ => { continue },
        };

        updates.push((p, update));

    }

    updates
}

#[aoc(day9, part1)]
fn part1(input: &Input) -> usize {
    let mut grid = input.clone();

    loop {
        let updates = compute_updates(&grid);

        if updates.is_empty() {
            break;
        }

        for (p, t) in &updates {
            grid.set(p, *t);
        }
    }

    grid.into_iter()
        .map(|(Position(i, j), t)| {
            let tile_cost = match t {
                Tile::Obstruction => 0,
                Tile::Damage => 0,
                Tile::Vertical => 2,
                Tile::Horizontal => 3,
                Tile::CornerDownRight => 5,
                Tile::CornerDownLeft => 7,
                Tile::CornerUpRight => 11,
                Tile::CornerUpLeft => 13,
            };

            tile_cost * (1 + i + j * 1000) as usize
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const EXAMPLE1: &str = indoc! {"
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
    "};

    const EXAMPLE2: &str = indoc! {"
        F-7
        |#|
        L-J
    "};

    const EXAMPLE3: &str = indoc! {"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........
    "};

    #[test]
    fn part1_example1() {
        assert_eq!(290521, part1(&parse(EXAMPLE1).unwrap()));
    }

    #[test]
    fn part1_example2() {
        assert_eq!(50104, part1(&parse(EXAMPLE2).unwrap()));
    }

    #[test]
    fn part1_example3() {
        assert_eq!(1853455, part1(&parse(EXAMPLE3).unwrap()));
    }

    #[test]
    fn part1_input() {
        assert_eq!(7987654246, part1(&parse(include_str!("../input/2026/day9.txt")).unwrap()));
    }
}
