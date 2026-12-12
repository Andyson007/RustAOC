#![feature(test)]
extern crate test;
use day_09::cell::{Cell, force_border, mark_obstacles, offset, DIRS};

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
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            propagate_cell((x, y), &mut grid);
        }
    }
    calculate(&grid)
}

pub fn propagate_cell((x, y): (usize, usize), grid: &mut [Vec<Cell>]) {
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
            let prev = grid[new_y][new_x];
            if grid[y][x].must(dir) {
                grid[new_y][new_x].force(-dir);
            } else if !grid[y][x].can(dir) {
                grid[new_y][new_x].make_impossible(-dir);
            }
            if grid[new_y][new_x] != prev {
                todo.push((new_x, new_y));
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
        assert_eq!(ans, 1853455);
    }

    #[bench]
    fn p1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        let ans = solve(parse(input));
        assert_eq!(ans, 7963537566);
        b.iter(|| solve(parse(input)));
    }
}
