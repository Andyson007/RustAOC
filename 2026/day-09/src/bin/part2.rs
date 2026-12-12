#![feature(test)]
extern crate test;
use std::{
    hint::black_box,
    num::{NonZero, NonZeroUsize},
};

use day_09::cell::{Cell, DIRS, Pos, force_border, mark_obstacles, offset};

fn main() {
    // for i in 0..1000 {
        let input = black_box(include_str!("../../input"));
        let ans = solve(parse(input));
        // println!("{ans}");
        black_box(ans);
    // }
}

fn parse(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .map(|line| line.chars().map(Cell::from_char).collect())
        .collect()
}

fn solve(mut grid: Vec<Vec<Cell>>) -> usize {
    let height = grid.len();
    force_border(&mut grid);
    // display(&grid);
    mark_obstacles(&mut grid);
    let mut dsu = Dsu::with_capacity(grid.len() * grid[0].len());

    while {
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                propagate_cell((x, y), &mut grid, &mut dsu);
            }
        }
        grid.iter()
            .any(|row| row.iter().any(|cell| !cell.is_determined()))
    } {}
    // display(&grid);
    calculate(&grid)
}

struct Dsu {
    parents: Vec<Option<NonZero<usize>>>,
}

impl Dsu {
    #[allow(unused)]
    pub fn new() -> Self {
        Self::with_capacity(0)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            parents: vec![None; capacity + 1],
        }
    }

    pub fn make_eq(&mut self, a: usize, b: usize) -> bool {
        let a_parent = self.get_parent(NonZeroUsize::new(a + 1).unwrap());
        let b_parent = self.get_parent(NonZeroUsize::new(b + 1).unwrap());
        if a_parent != b_parent {
            self.parents[b_parent.get()] = Some(a_parent);
            true
        } else {
            false
        }
    }

    pub fn are_eq(&mut self, a: usize, b: usize) -> bool {
        let a_parent = self.get_parent(NonZeroUsize::new(a + 1).unwrap());
        let b_parent = self.get_parent(NonZeroUsize::new(b + 1).unwrap());
        a_parent == b_parent
    }

    pub fn get_parent(&mut self, i: NonZero<usize>) -> NonZero<usize> {
        let Some(elem) = self.parents[i.get()] else {
            return i;
        };
        let ret = self.get_parent(elem);
        self.parents[i.get()] = Some(ret);
        ret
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

fn propagate_cell((x, y): (usize, usize), grid: &mut [Vec<Cell>], dsu: &mut Dsu) {
    if grid[y][x].is_obstacle() {
        return;
    }
    let width = grid[0].len();
    let height = grid.len();
    let mut todo = vec![(x, y)];
    while let Some((x, y)) = todo.pop() {
        for dir in DIRS {
            let Some((new_x, new_y)) = offset((x, y), (width, height), dir) else {
                continue;
            };
            let prev = grid[y][x];
            let prev_new = grid[new_y][new_x];
            let mut add_self = false;
            let mut add_new = false;
            if grid[y][x].must(dir) {
                if dsu.make_eq(y + x * height, new_y + new_x * height) {
                    add_self = true;
                    add_new = true;
                };
                grid[new_y][new_x].force(-dir);
            }
            if !grid[y][x].can(dir) {
                grid[new_y][new_x].make_impossible(-dir);
            }
            if grid[y][x].can(dir)
                && !grid[y][x].must(dir)
                && dsu.are_eq(y + x * height, new_y + new_x * height)
            {
                grid[y][x].make_impossible(dir);
                grid[new_y][new_x].make_impossible(-dir);
            }
            if add_self || prev != grid[y][x] {
                todo.push((x, y));
            }
            if add_new || prev_new != grid[new_y][new_x] {
                todo.push((new_x, new_y));
            }
        }
    }
}

#[allow(unused)]
fn display(grid: &[Vec<Cell>]) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            print!("{}", grid[y][x]);
        }
        println!();
    }
    println!();
}

#[cfg(test)]
mod tests {
    use crate::display;
    use crate::{parse, solve};
    use test::Bencher;
    use test::black_box;

    #[test]
    fn part1_example() {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        let ans = solve(parse(input));
        assert_eq!(ans, 2663193);
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        let ans = solve(parse(input));
        assert_eq!(ans, 8696103807);
        b.iter(|| solve(parse(input)));
    }
}
