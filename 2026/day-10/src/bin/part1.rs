#![feature(binary_heap_as_mut_slice)]

use day_10::{DIRS, Dir, Pos};

use std::collections::{BinaryHeap, HashSet};

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|x| solve_maze(x.as_bytes()))
        .product()
}

fn solve_maze(maze: &[u8]) -> usize {
    let maze_count = maze
        .split(|x| *x == b'\n')
        .nth(1)
        .unwrap()
        .iter()
        .filter(|x| **x == b'@')
        .count();
    let mut mazes = Vec::new();
    let width = maze.split(|x| *x == b'\n').next().unwrap().len();
    let _height = maze.split(|x| *x == b'\n').count();
    let len_per_maze = (width - 1) / maze_count + 1;
    for i in 0..maze_count {
        let mut grid = Vec::new();
        for x in ((len_per_maze - 1) * i..).take(len_per_maze) {
            let mut to_push = Vec::with_capacity(len_per_maze);
            for row in maze.split(|x| *x == b'\n').filter(|x| !x.is_empty()) {
                match row[x] {
                    b'#' => to_push.push(false),
                    b'.' | b'@' | b'S' => to_push.push(true),
                    _ => unreachable!(),
                }
            }
            grid.push(to_push);
        }
        mazes.push(grid);
    }
    let mut sum = 0;
    'outer: for maze in mazes {
        let state = State {
            robot: Pos::new(1, 1),
            dist: 0,
            heuristic: 2 * len_per_maze - 2,
            shelter: Pos::new(len_per_maze as u8 - 2, len_per_maze as u8 - 2),
        };
        let mut visited = HashSet::new();
        visited.insert(state.robot);
        let mut heap = BinaryHeap::new();
        heap.push(state);

        while let Some(node) = heap.pop() {
            for dir in DIRS {
                let next_state = node.clone().with_move(dir, &maze);
                if next_state.robot == node.shelter {
                    sum += node.dist + 1;
                    continue 'outer;
                }
                if visited.insert(next_state.robot) {
                    heap.push(next_state);
                } else {
                    // SAFETY
                    // 0 < i < slice.len() -> slice[(i - 1) / 2] >= slice[i]
                    let slice = unsafe { heap.as_mut_slice() };
                    let Some(pos) = slice.iter().position(|x| x.robot == next_state.robot) else {
                        continue;
                    };
                    if slice[pos].dist <= next_state.dist {
                        continue;
                    }
                    slice[pos].dist = next_state.dist;
                    let mut i = pos;
                    while i > 0 && slice[(i - 1) / 2] > slice[i] {
                        slice.swap((i - 1) / 2, i);
                        i = (i - 1) / 2;
                    }
                }
            }
        }
        panic!();
    }
    assert_ne!(sum, 0);
    sum
}

#[allow(unused)]
fn display(grid: &[Vec<bool>], robot: Pos, shelter: Pos) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let pos = Pos::new(x as u8, y as u8);
            if pos == robot {
                eprint!("@");
            } else if pos == shelter {
                eprint!("S");
            } else if grid[y][x] {
                eprint!(".");
            } else {
                eprint!("#")
            }
        }
        eprintln!();
    }
}

#[derive(Debug, Clone)]
struct State {
    robot: Pos,
    dist: usize,
    heuristic: usize,
    shelter: Pos,
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.dist == other.dist
    }
}

impl Eq for State {}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (other.dist + other.heuristic).cmp(&(self.dist + self.heuristic))
    }
}

impl State {
    pub fn h(&self) -> usize {
        self.robot.dist(self.shelter)
    }

    pub fn with_move(mut self, dir: Dir, maze: &[Vec<bool>]) -> Self {
        let pos = self.robot + dir;
        if maze[pos] {
            self.robot = pos;
            self.dist += 1;
        }
        self.heuristic = self.h();
        self
    }
}
#[cfg(test)]
mod test {
    use crate::{solve, solve_maze};

    #[test]
    fn example() {
        let ans = solve(
            r"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
        );
        assert_eq!(ans, 48384)
    }

    #[test]
    fn single_maze() {
        let ans = solve_maze(
            "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"
                .as_bytes(),
        );
        assert_eq!(ans, 28)
    }

    #[test]
    fn harder_single_maze() {
        let ans = solve_maze(
            "#################
#@......#.......#
#.###.#.#.#.###.#
#.#.#.#.#.#...#.#
#.#.#.###.###.###
#.#.#.....#.#...#
#.#.#######.###.#
#.#.....#...#...#
#.###.#.#.#.#.#.#
#.....#...#.#.#.#
#########.###.#.#
#.....#...#...#.#
#.###.#####.###.#
#.#.........#...#
#.###########.###
#.........#....S#
#################"
                .as_bytes(),
        );
        assert_ne!(ans, 0)
    }
}
