#![feature(test)]
use std::fmt::Display;

extern crate test;

fn main() {
    let ans = solve(parse(include_str!("../../input")));
    println!("{ans}")
}

fn parse(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .map(|line| line.chars().map(Cell::from_char).collect())
        .collect()
}

pub fn solve(mut grid: Vec<Vec<Cell>>) -> usize {
    let mut progress = true;
    let height = grid.len();
    let width = grid[0].len();
    while progress {
        progress = false;
        for y in 0..height {
            for x in 0..width {
                if grid[y][x] != Cell::Damaged {
                    continue;
                }
                let left = match (x != 0).then(|| &grid[y][x - 1]) {
                    None => (false, false),
                    Some(a) => match a.has_connection(Dir::Right) {
                        Some(b) => (b, true),
                        None => (true, false),
                    },
                };
                let right = match grid[y].get(x + 1) {
                    None => (false, false),
                    Some(a) => match a.has_connection(Dir::Left) {
                        Some(b) => (b, true),
                        None => (true, false),
                    },
                };
                let up = match (y != 0).then(|| &grid[y - 1][x]) {
                    None => (false, false),
                    Some(a) => match a.has_connection(Dir::Down) {
                        Some(b) => (b, true),
                        None => (true, false),
                    },
                };
                let down = match grid.get(y + 1) {
                    None => (false, false),
                    Some(row) => match row[x].has_connection(Dir::Up) {
                        Some(b) => (b, true),
                        None => (true, false),
                    },
                };

                let Some(cell) = Cell::from_dirs(left.0, right.0, up.0, down.0).or_else(|| {
                    Cell::from_dirs(
                        left.0 && left.1,
                        right.0 && right.1,
                        up.0 && up.1,
                        down.0 && down.1,
                    )
                }) else {
                    continue;
                };
                grid[y][x] = cell;
                progress = true;
            }
        }
        for y in 0..height {
            for x in 0..width {
                print!("{}", grid[y][x]);
            }
            println!();
        }
        println!();
    }
    let mut sum = 0;
    for y in 0..height {
        for x in 0..width {
            print!("{}", grid[y][x]);
            sum += grid[y][x].get_value() * (1 + y + 1000 * x);
        }
        println!();
    }
    sum
}

enum Dir {
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, PartialEq, Eq)]
enum Cell {
    Obstruction,
    Damaged,
    Horizontal,
    Vertical,
    BR,
    TL,
    TR,
    BL,
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Cell::Obstruction => '#',
                Cell::Damaged => '.',
                Cell::Horizontal => '─',
                Cell::Vertical => '│',
                Cell::BR => '┌',
                Cell::TL => '┘',
                Cell::TR => '└',
                Cell::BL => '┐',
            }
        )
    }
}

impl Cell {
    pub fn from_dirs(left: bool, right: bool, up: bool, down: bool) -> Option<Self> {
        match (left, right, up, down) {
            (true, true, false, false) => Some(Self::Horizontal),
            (true, false, true, false) => Some(Self::TL),
            (true, false, false, true) => Some(Self::BL),
            (false, true, true, false) => Some(Self::TR),
            (false, true, false, true) => Some(Self::BR),
            (false, false, true, true) => Some(Self::Vertical),
            (true, true, true, false)
            | (true, true, false, true)
            | (false, true, false, false)
            | (true, false, true, true)
            | (true, false, false, false)
            | (false, true, true, true)
            | (false, false, true, false)
            | (false, false, false, true)
            | (false, false, false, false)
            | (true, true, true, true) => None,
        }
    }
    pub fn has_connection(&self, dir: Dir) -> Option<bool> {
        match self {
            Cell::Obstruction => Some(false),
            Cell::Damaged => None,
            Cell::Horizontal => Some(matches!(dir, Dir::Left | Dir::Right)),
            Cell::Vertical => Some(matches!(dir, Dir::Up | Dir::Down)),
            Cell::BR => Some(matches!(dir, Dir::Down | Dir::Right)),
            Cell::TL => Some(matches!(dir, Dir::Up | Dir::Left)),
            Cell::TR => Some(matches!(dir, Dir::Up | Dir::Right)),
            Cell::BL => Some(matches!(dir, Dir::Down | Dir::Left)),
        }
    }
    pub fn from_char(c: char) -> Self {
        match c {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::BR,
            '7' => Self::BL,
            'L' => Self::TR,
            'J' => Self::TL,
            x => panic!("Could not recognize: {x}"),
        }
    }

    pub fn get_value(&self) -> usize {
        match self {
            Cell::Obstruction => 0,
            Cell::Damaged => 0,
            Cell::Horizontal => 3,
            Cell::Vertical => 2,
            Cell::BR => 5,
            Cell::BL => 7,
            Cell::TR => 11,
            Cell::TL => 13,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{parse, solve};
    use test::Bencher;
    use test::black_box;

    #[test]
    fn example1() {
        let ans = solve(parse(
            "F-7
|#|
L-J",
        ));
        assert_eq!(ans, 50104)
    }

    #[test]
    fn example2() {
        let ans = solve(parse(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        ));
        assert_eq!(ans, 1853455)
    }

    #[bench]
    fn p1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        let ans = solve(parse(input));
        assert_eq!(ans, 7963537566);
        b.iter(|| solve(parse(input)));
    }
}
