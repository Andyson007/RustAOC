#![feature(test)]
extern crate test;
use std::{fmt::Display, ops::Neg};

fn main() {
    let ans = solve(parse(include_str!("../../input")));
    println!("{ans}");
}

fn parse(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .map(|line| line.chars().map(Cell::from_char).collect())
        .collect()
}

fn solve(mut grid: Vec<Vec<Cell>>) -> usize {
    force_border(&mut grid);
    mark_obstacles(&mut grid);
    display(&grid);
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            propagate_cell((x, y), &mut grid);
        }
    }
    eprintln!("{:06b}", grid[0][1].0);
    propagate_cell((0, 0), &mut grid);
    eprintln!("{:06b}", grid[0][1].0);
    propagate_cell((2, 0), &mut grid);
    eprintln!("{:06b}", grid[0][1].0);
    display(&grid);
    grid.iter()
        .map(|row| row.iter().map(|x| x.get_value()).sum::<usize>())
        .sum()
}

fn force_border(grid: &mut [Vec<Cell>]) {
    let width = grid[0].len();
    let height = grid.len();

    for i in 0..width {
        grid[0][i].make_impossible(Dir::Up);
        grid[height - 1][i].make_impossible(Dir::Down);
    }
    for i in 0..height {
        grid[i][0].make_impossible(Dir::Left);
        grid[i][width - 1].make_impossible(Dir::Right);
    }
}

fn propagate_cell((x, y): (usize, usize), grid: &mut [Vec<Cell>]) {
    let width = grid[0].len();
    let height = grid.len();
    let mut todo = vec![(x, y)];
    while let Some((x, y)) = todo.pop() {
        eprintln!("{todo:?}: {x}, {y}");
        for dir in DIRS.iter().chain(&DIRS) {
            let Some((new_x, new_y)) = offset((x, y), (width, height), *dir) else {
                continue;
            };
            eprint!("{dir:?} ");
            let prev = grid[new_y][new_x];
            if grid[y][x].must(*dir) {
                eprintln!("must");
                grid[new_y][new_x].force(-*dir);
            } else if !grid[y][x].can(*dir) {
                eprintln!("can't");
                grid[new_y][new_x].make_impossible(-*dir);
            } else {
                eprintln!();
            }
            if grid[new_y][new_x] != prev {
                eprintln!("{:06b} {:06b}", prev.0, grid[new_y][new_x].0);
                todo.push((new_x, new_y));
            }
        }
    }
}

fn mark_obstacles(grid: &mut [Vec<Cell>]) {
    let width = grid[0].len();
    let height = grid.len();
    for y in 0..height {
        for x in 0..width {
            // is this an obstacle
            if grid[y][x].0 == 0 {
                for dir in DIRS {
                    let Some((new_x, new_y)) = offset((x, y), (width, height), dir) else {
                        continue;
                    };
                    grid[new_y][new_x].make_impossible(-dir);
                }
            }
        }
    }
}

fn calculate(grid: &[Vec<Cell>]) -> usize {
    let mut sum = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            sum += grid[y][x].get_value() * (1 + y + 1000 * x);
        }
    }
    sum
}

fn display(grid: &[Vec<Cell>]) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            print!("{}", grid[y][x]);
        }
        println!();
    }
    println!();
}

#[derive(Clone, Copy, Debug)]
enum Dir {
    Right,
    Left,
    Up,
    Down,
}

const DIRS: [Dir; 4] = [Dir::Right, Dir::Left, Dir::Up, Dir::Down];

fn offset(
    (x, y): (usize, usize),
    (width, height): (usize, usize),
    dir: Dir,
) -> Option<(usize, usize)> {
    Some(match dir {
        Dir::Right if x != width - 1 => (x + 1, y),
        Dir::Left if x != 0 => (x - 1, y),
        Dir::Up if y != 0 => (x, y - 1),
        Dir::Down if y != height - 1 => (x, y + 1),
        _ => return None,
    })
}

impl Neg for Dir {
    type Output = Self;

    fn neg(self) -> Self::Output {
        match self {
            Dir::Right => Dir::Left,
            Dir::Left => Dir::Right,
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
        }
    }
}

fn get_dir_mask(dir: Dir) -> u8 {
    match dir {
        Dir::Right => 0b011001,
        Dir::Left => 0b100101,
        Dir::Up => 0b001110,
        Dir::Down => 0b110010,
    }
}

// 0: Horizontal
// 1: Vertical
// 2: TL
// 3: TR
// 4: BR
// 5: BL
#[derive(Copy, Clone, PartialEq, Eq)]
struct Cell(u8);

impl Cell {
    pub fn can(self, dir: Dir) -> bool {
        get_dir_mask(dir) & self.0 != 0
    }

    pub fn must(&self, dir: Dir) -> bool {
        get_dir_mask(dir) & self.0 == self.0
    }

    pub fn force(&mut self, dir: Dir) {
        self.0 &= get_dir_mask(dir);
    }
    pub fn make_impossible(&mut self, dir: Dir) {
        self.0 &= !get_dir_mask(dir);
    }

    pub fn from_char(c: char) -> Self {
        Self(match c {
            '#' => 0,
            '.' => 0b111111,
            '-' | '─' => 0b000001,
            '|' | '│' => 0b000010,
            'J' | '┘' => 0b000100,
            'L' | '└' => 0b001000,
            'F' | '┌' => 0b010000,
            '7' | '┐' => 0b100000,
            x => panic!("Could not recognize: {x}"),
        })
    }

    pub fn get_value(self) -> usize {
        match self.0 {
            0b000001 => 3,
            0b000010 => 2,
            0b000100 => 13,
            0b001000 => 11,
            0b010000 => 5,
            0b100000 => 7,
            _ => panic!("Not fully deduced"),
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self.0 {
                0b000001 => '─',
                0b000010 => '│',
                0b000100 => '┘',
                0b001000 => '└',
                0b010000 => '┌',
                0b100000 => '┐',
                0 => '#',
                _ => '.',
            }
        )
    }
}
