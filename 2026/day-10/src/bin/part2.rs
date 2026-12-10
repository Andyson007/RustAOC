#![feature(test)]

#[cfg(feature = "hashbrown")]
use hashbrown::HashSet;
#[cfg(not(feature = "hashbrown"))]
use std::collections::HashSet;
extern crate test;
#[cfg(feature = "moves")]
use day_10::display_dirs;
use day_10::{DIRS, Dir, Pos, stackvec::StackVec};
#[cfg(feature = "threads")]
use std::thread;
use std::{hint::black_box, mem};

fn main() {
    // for _ in 0..100 {
        let ans = solve(black_box(include_str!("../../input")));
        black_box(ans);
        // println!("{ans}");
    // }
}

#[cfg(not(feature = "threads"))]
pub fn solve(input: &str) -> usize {
    input
        .split("\n\n")
        .map(|x| solve_maze(x.as_bytes()))
        // .enumerate()
        // .inspect(|(i, x)| eprintln!("Solved {i}: {x}"))
        // .map(|x| x.1)
        .product()
}

#[cfg(feature = "threads")]
pub fn solve(input: &str) -> usize {
    thread::scope(|s| {
        let handles = input
            .split("\n\n")
            .map(|x| s.spawn(|| solve_maze(x.as_bytes())))
            .collect::<Vec<_>>();
        let mut product = 1;
        for handle in handles {
            product *= handle.join().unwrap();
        }
        product
    })
}

struct Maze {
    grid: Vec<Vec<Option<usize>>>,
    transition: Vec<Vec<[Pos; 4]>>,
}

impl Maze {
    fn new(grid: &[Vec<bool>]) -> Maze {
        let mut new = vec![vec![None; grid[0].len()]; grid.len()];
        let mut curr = vec![Pos::new(grid.len() as u8 - 2, grid[0].len() as u8 - 2)];
        let mut dist = 1;
        new[Pos::new(grid.len() as u8 - 2, grid[0].len() as u8 - 2)] = Some(0);
        while !curr.is_empty() {
            let mut next = Vec::new();
            for entry in curr {
                for dir in DIRS {
                    let new_pos = entry + dir;
                    if grid[new_pos] && new[new_pos].is_none() {
                        new[new_pos] = Some(dist);
                        next.push(new_pos);
                    }
                }
            }
            curr = next;
            dist += 1;
        }
        let mut transition = Vec::with_capacity(grid.len());
        transition.push(vec![]);
        for y in 1..grid.len() - 1 {
            let mut row = Vec::with_capacity(grid[0].len());
            row.push([Pos::new(0, 0); 4]);
            for x in 1..grid[0].len() - 1 {
                row.push(DIRS.map(|dir| {
                    let pos = Pos::new(x as u8, y as u8);
                    let new_pos = pos + dir;
                    if grid[new_pos] { new_pos } else { pos }
                }));
            }
            row.push([Pos::new(0, 0); 4]);
            transition.push(row);
        }

        Maze {
            grid: new,
            transition,
        }
    }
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
    let len_per_maze = (width - 1) / maze_count + 1;
    let rows: Vec<_> = maze
        .split(|x| *x == b'\n')
        .filter(|x| !x.is_empty())
        .collect();
    for i in 0..maze_count {
        let mut grid = Vec::new();
        for row in &rows {
            let mut to_push = Vec::with_capacity(len_per_maze);
            for x in ((len_per_maze - 1) * i..).take(len_per_maze) {
                match row[x] {
                    b'#' => to_push.push(false),
                    b'.' | b'@' | b'S' => to_push.push(true),
                    _ => unreachable!(),
                }
            }
            grid.push(to_push);
        }
        mazes.push(Maze::new(&grid));
    }
    let state = State {
        robots: vec![Pos::new(1, 1); maze_count].into(),
        dist: 0,
        #[cfg(feature = "moves")]
        moves: vec![],
        heuristic: 2 * len_per_maze - 2,
    };
    let mut visited = HashSet::new();
    let mut heap = Queue::new();
    heap.push(state);
    loop {
        let (weight, nodes) = heap.pop();
        for node in nodes {
            if let Some(x) = handle_node(weight, node, &mut heap, &mut visited, &mazes) {
                return x;
            }
        }
    }
}

fn handle_node(
    weight: usize,
    node: State,
    heap: &mut Queue,
    visited: &mut HashSet<StackVec<12, Pos>>,
    mazes: &[Maze],
) -> Option<usize> {
    if !visited.insert(node.robots.clone()) {
        return None;
    }
    if node.heuristic == 0 {
        #[cfg(feature = "moves")]
        display_dirs(&node.moves);
        // println!("Explored: {}", visited.len());
        // println!("Btree: {}", heap.len());
        return Some(node.dist);
    }
    for dir in DIRS {
        let next_state = node.clone().with_move(dir, &mazes);
        if next_state.dist + next_state.heuristic == weight {
            if let Some(x) = handle_node(weight, next_state, heap, visited, mazes) {
                return Some(x);
            }
        } else {
            heap.push(next_state);
        }
    }
    None
}

struct Queue {
    data: Vec<Vec<State>>,
    min: usize,
}

impl Queue {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            min: 0,
        }
    }

    pub fn push(&mut self, data: State) {
        let idx = data.dist + data.heuristic;
        while self.data.len() <= idx {
            self.data.push(Vec::new());
        }
        self.data[idx].push(data);
        self.min = self.min.min(idx);
    }

    pub fn pop(&mut self) -> (usize, Vec<State>) {
        while self.data.get(self.min).unwrap().is_empty() {
            self.min += 1;
        }
        (
            self.min,
            mem::take(&mut self.data[self.min]),
        )
    }
}

#[allow(unused)]
fn display(mazes: &[Maze], robot: &[Pos]) {
    for y in 0..mazes[0].grid.len() {
        for maze in 0..mazes.len() {
            for x in 0..mazes[0].grid[0].len() {
                let pos = Pos::new(x as u8, y as u8);
                if pos == robot[maze] {
                    eprint!("@");
                } else if matches!(mazes[maze].grid[y][x], Some(0)) {
                    eprint!("S");
                } else if let Some(_dist) = mazes[maze].grid[y][x] {
                    eprint!(".");
                } else {
                    eprint!("#")
                }
            }
            eprint!(" ");
        }
        eprintln!();
    }
    eprintln!();
}

#[derive(Debug, Clone)]
struct State {
    robots: StackVec<12, Pos>,
    dist: usize,
    heuristic: usize,
    #[cfg(feature = "moves")]
    moves: Vec<Dir>,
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
    pub fn h(&self, mazes: &[Maze]) -> usize {
        mazes
            .iter()
            .zip(self.robots.iter())
            .map(|(maze, robot)| maze.grid[robot].unwrap())
            .max()
            .unwrap()
    }

    pub fn with_move(mut self, dir: Dir, mazes: &[Maze]) -> Self {
        for (robot, maze) in self.robots.iter_mut().zip(mazes) {
            *robot = maze.transition[*robot][dir];
        }
        #[cfg(feature = "moves")]
        self.moves.push(dir);
        self.dist += 1;
        self.heuristic = self.h(mazes);
        self
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use test::Bencher;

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
        assert_eq!(ans, 21 * 16 * 34)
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
        assert_eq!(ans, 21)
    }

    #[bench]
    fn full(b: &mut Bencher) {
        let input = include_str!("../../input");
        let ans = solve(input);
        assert_eq!(ans, 745915392);
        b.iter(|| solve(black_box(input)))
    }

    #[bench]
    fn subtask_0(b: &mut Bencher) {
        let input = "#################################
#@......#@#.....#@......#@....#.#
#.#####.#.#.#######.###.#.###.#.#
#.#.....#.#.....#...#...#...#...#
#.###.###.#####.#.#####.#######.#
#.#.#.#.#.#...#.#.#...#.#...#...#
#.#.#.#.#.#.#.#.#.#.#.#.#.###.###
#...#..S#...#..S#...#.#S#......S#
#################################";
        let ans = solve_maze(input.as_bytes());
        assert_eq!(ans, 27);
        b.iter(|| solve_maze(black_box(input.as_bytes())));
    }

    #[bench]
    fn subtask_1(b: &mut Bencher) {
        let input = "#########################################################################
#@....#@#...#@....#@#.#.#@....#@#...#@#...#@....#@#...#@....#@....#@....#
#.#####.###.#.###.#.#.#.#.###.#.#.#.#.#.###.###.#.#.#.#.###.###.#.#.#.###
#.....#.....#.#...#.#.#.#...#.#.#.#.#.#.#.#.#...#...#.#.#...#.#.#.#.#.#.#
#.###.#####.###.#.#.#.#.###.###.###.#.#.#.###.#######.#.#####.###.#.#.#.#
#.#..S#....S#...#S#....S#....S#....S#....S#....S#....S#....S#....S#.#..S#
#########################################################################";
        let ans = solve_maze(input.as_bytes());
        assert_eq!(ans, 24);
        b.iter(|| solve_maze(black_box(input.as_bytes())));
    }

    #[bench]
    fn subtask_2(b: &mut Bencher) {
        let input = "#########################################
#@#.....#@......#@......#@......#@..#...#
#.###.#.#.#####.#.#####.#.#####.#.#.#.#.#
#...#.#.#.#.....#...#.#.#.#...#.#.#.#.#.#
###.#.#.#.#########.#.#.#.###.###.#.#.###
#.#.#.#.#...#...#...#...#...#...#.#.#...#
#.#.###.###.#.#.#.###.###.#.###.#.#####.#
#......S#.....#S#...#..S#.#....S#......S#
#########################################";
        let ans = solve_maze(input.as_bytes());
        assert_eq!(ans, 32);
        b.iter(|| solve_maze(black_box(input.as_bytes())));
    }

    #[bench]
    fn subtask_3(b: &mut Bencher) {
        let input = "#################################################
#@#.......#.....#@....#.......#.#@........#.....#
#.#.###.#.#.###.#.###.###.#####.#.#######.#.###.#
#.....#.#.#.#...#.#.......#.....#.#.....#.#.#.#.#
#####.#.###.#.#.#.#######.#.#####.#####.#.#.#.#.#
#...#.#.#...#.#.#...#.....#.#...#.....#...#...#.#
#.#####.#.###.#####.#######.#.#.#.###.#.#####.#.#
#.....#...#.#...#...#.....#.#.#.#...#.#...#.#.#.#
#####.#.###.###.#.#.#.###.#.###.#####.###.#.#.#.#
#.#...#.......#.#.#.#...#.#.....#.....#.....#.#.#
#.#.###########.#.#####.#.#####.#.#####.#####.###
#.#.............#...#...#.....#.#...#.....#...#.#
#.#############.#.#.#.#####.###.#.#.#######.###.#
#...#.....#...#.#.#.#.....#.....#.#...#.....#...#
#.###.###.#.#.#.#.#.#####.#######.###.#.#####.#.#
#.......#...#..S#.#............S#...#.........#S#
#################################################";
        let ans = solve_maze(input.as_bytes());
        assert_eq!(ans, 68);
        b.iter(|| solve_maze(black_box(input.as_bytes())));
    }

    #[bench]
    fn subtask_4(b: &mut Bencher) {
        let input = "#################################################################################################
#@......#.....#.....#.......#.......#...#.......#@............#.#.........#.........#.....#...#.#
#.#####.###.#.#.###.#.#.#####.#.#####.#.#######.###########.#.#.#.#####.#.###.#####.#.#####.#.#.#
#.#.......#.#...#...#.#.......#...#...#.......#.#...........#.#.#.....#.#.#...#.#.....#.....#...#
#.#######.#.#####.###.###########.#.#########.#.#.###########.#.#####.#.#.#.###.#.#####.#######.#
#.#...#...#.....#.#.#.#.#.........#.......#.#...#.....#...#.......#...#.#...#.....#.#...#.....#.#
#.#.#.#.#######.#.#.#.#.#.###.#####.#####.#.###.#.###.#.#.#######.#.###.#####.#####.#.#######.#.#
#.#.#.#.......#.#.#.....#...#.#...#.#.....#...#.#...#.#.#.......#.#.#...#...#.......#.......#.#.#
#.#.#.#######.#.#.#########.###.#.###.#####.###.###.#.#.#######.#.#.#.###.#.###############.#.#.#
#.#.#.#.......#.#...#.......#...#.....#.........#.#.#.#.#.....#.#.#.#...#.#.......#.........#...#
#.#.#.#.#######.###.#.#######.#########.#########.#.#.#.#.###.#.###.###.#.#######.#.#########.###
#...#.#.#...#.....#...#.....#.#.......#.....#...#.#.#...#...#...#.....#...#.....#.#.#.#.....#.#.#
#.###.#.#.#.#####.#.###.###.#.#.#.###.#####.###.#.#.#######.###.#.#####.###.###.#.#.#.#.###.#.#.#
#...#.#...#.#.....#.#...#.....#.#.#.#.....#.#...#.#.#...#...#.#.#.#...#...#.#.....#.#...#.#...#.#
###.#.#####.#.#####.#.###.#######.#.#####.#.#.#.#.#.###.#.###.#.#.#.#.#.###.#######.###.#.#####.#
#...#.#...#...#...#.#.#...#.....#.#.......#...#.#.#.....#...#...#.#.#.#.#...#.#...#...#...#.....#
#.###.#.#######.#.#.#.#.###.###.#.#############.#.#####.###.#####.#.#.###.###.#.#.#.#.###.#####.#
#.#.#.#...#.....#.#.#.#...#.#.#.#...#...........#.......#.#.#.....#.#...#...#.#.#.#.#.#.#.#.....#
#.#.#.###.#.#.#####.#.#####.#.#.###.#.#######.###.#######.#.#.#####.###.###.#.#.#.###.#.#.#.###.#
#.#.#.#...#.#.....#.#.......#.#...#.......#.#.#.#.#.......#.#.#...#...#.#...#.#.#.....#.#.#...#.#
#.#.#.#.#.#.#####.#.#########.###.#.#######.#.#.#.#######.#.#.#.#.###.#.#.###.#.#######.#.###.#.#
#...#.#.#.#.#.#...#.......#.....#.#...#.....#...#.#.......#.#.#.#...#.#.#.#...#.#.......#...#.#.#
###.#.#.###.#.#.#########.#####.#.#####.#######.#.#.###.###.#.#.###.#.#.#.#.###.###.###.###.#.#.#
#...#.#...#...#.#.......#...#...#.......#.....#.#...#...#...#.#...#...#.#.#.....#...#.....#...#.#
#.###.#.#.###.#.#.#####.###.#.#############.#.#.#########.#.#.###.#####.#.#######.#############.#
#...#.#.#...#.#...#...#.....#.#.............#.#.#.....#...#.#.#.#.....#.#.......#...#.........#.#
###.#.#####.#.#####.#.#######.#.#########.#####.#.###.#.###.#.#.#####.#.###.#.###.#.#.###.###.#.#
#.#.#.#.....#.#.....#.....#...#.#.......#.......#...#.#.#...#...#.#...#.....#.#...#...#.#...#.#.#
#.#.#.#.#####.#.#########.###.#.#.###.#.#########.#.#.#.#######.#.#.#########.#.#######.###.#.#.#
#...#.#.....#.#.#.....#...#...#.#.#...#.........#.#.#...#.....#...#...#...#.#.#.....#.....#.#.#.#
#####.#####.#.#.#####.#.###.#.#.###.###########.###.#####.###.###.###.#.#.#.#.#####.#.###.#.#.#.#
#.....#.....#...#...#.#.#...#.#...#.#.....#...#.#...#...#...#.....#...#.#.#.....#...#.#...#.#.#.#
#.#####.#######.#.#.#.#.#.###.###.#.#.###.#.###.#.###.#.#.#########.###.#.#######.#####.###.###.#
#...#...........#.#.#.#.#.#...#.#.#...#...#.....#...#.#...#.........#...#.......#.....#...#.#...#
#.#.#.###########.#.#.#.#.#.###.#.#####.#####.###.#.#.#####.#####.###.#########.#####.#.#.#.#.###
#.#.#...#.......#.#.#...#.#...#.#.....#.....#.#.#.#...#...#...#...#...#.......#.....#.#.#.#...#.#
#.#.#.###.#####.#.#.###.#.###.#.#####.#.###.#.#.#.#######.###.#####.###.#####.#.###.#.#.#.#####.#
#.#.#.#...#...#...#...#...#...#.....#.#.#.#.#...#.......#...#...#...#.#.#.....#...#.#.#.#.......#
#.#.###.###.#########.#####.#####.###.#.#.#.###########.###.###.#.###.#.#.###.###.#.#.#####.###.#
#.#...#...#.....#...#.....#.....#.#...#...#.....#.....#...#.#...#.#.....#...#...#.#.#.....#.#...#
#.###.###.###.#.#.#.#####.#####.#.#.###########.#.###.###.#.#.#.#.#.#######.#.###.#.#####.#.#.#.#
#.#.....#.....#...#.#...#...#.....#.....#.......#.#.#.#...#.#.#.#.#.#.......#.#...#.#.....#.#.#.#
###.###############.#.#####.###########.#.#####.#.#.#.#.###.#.###.#.#.#######.#.###.#.#####.#.#.#
#...#.....#.....#...#.#...#.#.......#...#.#...#.#.#.#...#...#...#.#.#.......#.#...#.#.#...#.#.#.#
#.###.#.###.#.###.###.#.#.#.#.#####.#.###.###.#.#.#.#####.#####.#.#########.#####.###.#.#.#.#.#.#
#.....#...#.#...#.#.....#.#.#.#.....#.#.....#...#.....#.......#.#.......#...#.....#...#.#.#.#.#.#
#.#######.#.###.#.#######.#.#.#.#####.#####.#.#######.#######.#.#######.#.#.#.#####.###.#.###.#.#
#.......#.....#...........#...#.............#..S#.............#...........#.#...........#.....#S#
#################################################################################################";
        let ans = solve_maze(input.as_bytes());
        assert_eq!(ans, 529);
        b.iter(|| solve_maze(black_box(input.as_bytes())));
    }
}
