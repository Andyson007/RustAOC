#![feature(test)]
extern crate test;

use std::collections::BinaryHeap;
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::ops::Neg;
use std::{
    fmt::Display,
    ops::{Add, Index, IndexMut},
};

const SIZE: usize = 19;

fn main() {
    for i in 0..100 {
        let input = black_box(include_str!("../../input"));
        let ans = solve(input);
    }
}

pub fn solve(input: &str) -> usize {
    let (keys, rec, mut mundane) = parse(input);
    for _ in 0..9 {
        let mut next_mundane = [const { None }; 256];
        for key in &keys {
            let next_lookup = get_next_lookup(&rec[*key].as_ref().unwrap().grid, &mundane);
            next_mundane[*key] = Some(next_lookup);
        }
        mundane = next_mundane;
    }
    mundane[b'T' as usize].unwrap()[Dir::Left][Dir::Right]
        .unwrap()
        .get()
        - 1
}

fn parse(
    input: &str,
) -> (
    Vec<usize>,
    [Option<RecursiveMaze>; 256],
    [Option<[[Option<NonZeroUsize>; 4]; 4]>; 256],
) {
    let mut rec = [const { None }; 256];
    let mut lookup = [const { None }; 256];
    let mut keys = Vec::new();
    for chunk in input.as_bytes().chunks(14 + (SIZE + 1) * SIZE * 2) {
        let name = chunk[6];
        let r_maze = &chunk[11..][..(SIZE + 1) * SIZE];
        let m_maze = &chunk[12 + (SIZE + 1) * SIZE..][..(SIZE + 1) * SIZE];
        rec[name as usize] = Some(RecursiveMaze::parse(r_maze));
        lookup[name as usize] = Some(parse_lookup(m_maze));
        keys.push(name as usize);
    }
    (keys, rec, lookup)
}

fn get_next_lookup(
    lettergrid: &[[u8; SIZE]; SIZE],
    lookup: &[Option<[[Option<NonZeroUsize>; 4]; 4]>; 256],
) -> [[Option<NonZeroUsize>; 4]; 4] {
    DIRS.map(|src| {
        DIRS.map(|dest| {
            (src != dest)
                .then(|| solve_simple(src, dest, lettergrid, lookup))
                .flatten()
        })
    })
}

fn solve_simple(
    src_dir: Dir,
    dest_dir: Dir,
    lettergrid: &[[u8; SIZE]; SIZE],
    lookup: &[Option<[[Option<NonZeroUsize>; 4]; 4]>; 256],
) -> Option<NonZeroUsize> {
    let src = dir_as_mundane_pos(src_dir);
    let dest = dir_as_mundane_pos(dest_dir);

    let mut heap = BinaryHeap::new();
    heap.push(State {
        pos: src,
        dir: -src_dir,
        dist: 0,
    });
    let mut visited = [[false; SIZE]; SIZE];

    while let Some(next) = heap.pop() {
        if visited[next.pos.y][next.pos.x] {
            continue;
        }
        visited[next.pos.y][next.pos.x] = true;
        let letter = lettergrid[next.pos.y][next.pos.x];
        let lookup = lookup[letter as usize].unwrap()[-next.dir];
        if next.pos == dest {
            return Some(NonZeroUsize::new(next.dist + lookup[dest_dir].unwrap().get()).unwrap());
        };
        for dir in DIRS {
            let Some(weight) = lookup[dir] else { continue };
            let Some(next_pos) = offset(next.pos, (SIZE, SIZE), dir) else {
                continue;
            };
            heap.push(State {
                pos: next_pos,
                dir,
                dist: weight.get() + next.dist,
            });
        }
    }
    None
}

#[derive(Debug, PartialEq, Eq)]
struct State {
    pos: Pos,
    dir: Dir,
    dist: usize,
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.dist.cmp(&other.dist)
    }
}

fn pos_as_dir(pos: Pos) -> Dir {
    if pos.x == SIZE / 2 && pos.y == 0 {
        return Dir::Up;
    }
    if pos.x == SIZE / 2 && pos.y == SIZE {
        return Dir::Down;
    }
    if pos.x == 0 && pos.y == SIZE / 2 {
        return Dir::Left;
    }
    if pos.x == SIZE && pos.y == SIZE / 2 {
        return Dir::Right;
    }
    panic!()
}

#[derive(Debug, Clone)]
struct RecursiveMaze {
    grid: [[u8; SIZE]; SIZE],
}

impl RecursiveMaze {
    pub fn parse(maze: &[u8]) -> Self {
        Self {
            grid: *maze
                .chunks(SIZE + 1)
                .map(|row| *row[..SIZE].as_array().unwrap())
                .collect::<Vec<_>>()
                .as_array()
                .unwrap(),
        }
    }
}

fn dir_as_mundane_pos(dir: Dir) -> Pos {
    match dir {
        Dir::Up => Pos::new(SIZE / 2, 0),
        Dir::Down => Pos::new(SIZE / 2, SIZE - 1),
        Dir::Left => Pos::new(0, SIZE / 2),
        Dir::Right => Pos::new(SIZE - 1, SIZE / 2),
    }
}

fn parse_lookup(maze: &[u8]) -> [[Option<NonZeroUsize>; 4]; 4] {
    let grid = maze
        .chunks(SIZE + 1)
        .map(|line| {
            line.iter()
                .take(SIZE)
                .map(|x| *x == b'.')
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    // display_grid(&grid);

    DIRS.map(|src| {
        DIRS.map(|target| {
            if src == target {
                return None;
            }
            solve_mundane(dir_as_mundane_pos(src), dir_as_mundane_pos(target), &grid)
        })
    })
}

fn solve_mundane(src: Pos, target: Pos, grid: &[Vec<bool>]) -> Option<NonZeroUsize> {
    let mut curr = vec![src];
    let mut visited = [[false; SIZE]; SIZE];
    visited[src.y][src.x] = true;
    let mut dist = 2;
    while !curr.is_empty() {
        let mut next = Vec::new();
        for pos in curr {
            for dir in DIRS {
                let Some(newpos) = offset(pos, (SIZE, SIZE), dir) else {
                    continue;
                };
                if !grid[newpos] {
                    continue;
                }
                if visited[newpos.y][newpos.x] {
                    continue;
                }
                visited[newpos.y][newpos.x] = true;
                if newpos == target {
                    return Some(NonZeroUsize::new(dist).unwrap());
                }
                next.push(newpos)
            }
        }
        dist += 1;
        curr = next;
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Pos {
    x: usize,
    y: usize,
}

impl<T> IndexMut<Pos> for [Vec<T>] {
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        self.index_mut(index.y as usize).index_mut(index.x as usize)
    }
}

impl<T> Index<Pos> for [Vec<T>] {
    type Output = T;

    fn index(&self, index: Pos) -> &Self::Output {
        self.index(index.y as usize).index(index.x as usize)
    }
}

impl<T> IndexMut<Pos> for Vec<Vec<T>> {
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        self.index_mut(index.y as usize).index_mut(index.x as usize)
    }
}

impl<T> Index<Pos> for Vec<Vec<T>> {
    type Output = T;

    fn index(&self, index: Pos) -> &Self::Output {
        self.index(index.y as usize).index(index.x as usize)
    }
}

impl Pos {
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub fn dist(self, other: Self) -> usize {
        (self.x.abs_diff(other.x) + self.y.abs_diff(other.y)) as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

pub const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];
pub fn offset(Pos { x, y }: Pos, (width, height): (usize, usize), dir: Dir) -> Option<Pos> {
    Some(match dir {
        Dir::Right if x != width - 1 => Pos::new(x + 1, y),
        Dir::Left if x != 0 => Pos::new(x - 1, y),
        Dir::Up if y != 0 => Pos::new(x, y - 1),
        Dir::Down if y != height - 1 => Pos::new(x, y + 1),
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

impl Add<Dir> for Pos {
    type Output = Pos;

    fn add(self, rhs: Dir) -> Self::Output {
        match rhs {
            Dir::Up => Pos {
                x: self.x,
                y: self.y - 1,
            },
            Dir::Down => Pos {
                x: self.x,
                y: self.y + 1,
            },
            Dir::Left => Pos {
                x: self.x - 1,
                y: self.y,
            },
            Dir::Right => Pos {
                x: self.x + 1,
                y: self.y,
            },
        }
    }
}

impl From<(usize, usize)> for Pos {
    fn from((x, y): (usize, usize)) -> Self {
        Self::new(x, y)
    }
}

impl<T> IndexMut<Dir> for [T; 4] {
    fn index_mut(&mut self, dir: Dir) -> &mut Self::Output {
        match dir {
            Dir::Up => &mut self[0],
            Dir::Down => &mut self[1],
            Dir::Left => &mut self[2],
            Dir::Right => &mut self[3],
        }
    }
}

impl<T> Index<Dir> for [T; 4] {
    type Output = T;

    fn index(&self, dir: Dir) -> &Self::Output {
        match dir {
            Dir::Up => &self[0],
            Dir::Down => &self[1],
            Dir::Left => &self[2],
            Dir::Right => &self[3],
        }
    }
}

impl Display for Dir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Dir::Up => write!(f, "U"),
            Dir::Down => write!(f, "D"),
            Dir::Left => write!(f, "L"),
            Dir::Right => write!(f, "R"),
        }
    }
}

fn display_grid(grid: &[Vec<bool>]) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            eprint!("{}", if grid[y][x] { '.' } else { '#' });
        }
        eprintln!();
    }
    eprintln!();
}

fn display_grid_with_pos(grid: &[Vec<bool>], pos: Pos) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if pos == Pos::new(x, y) {
                eprint!("X")
            } else {
                eprint!("{}", if grid[y][x] { '.' } else { '#' });
            }
        }
        eprintln!();
    }
    eprintln!();
}

pub fn display_dirs(dirs: &[Dir]) {
    for dir in dirs {
        eprint!("{dir}");
    }
    eprintln!();
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use test::Bencher;

    use crate::{Dir, SIZE, dir_as_mundane_pos, display_grid, solve, solve_mundane};

    #[test]
    fn mundaneT() {
        let maze = "#########.#########
#...#.#.....#.....#
###.#.#####.#.###.#
#...#.#.#.....#...#
###.#.#.###.###.###
#.#.#.........#...#
#.#.###.#########.#
#.....#.#.#.....#.#
#####.###.#.#######
....#.#.#.#...#.#..
###.#.#.#.#.###.#.#
#.#...#.........#.#
#.###.###.###.#.#.#
#.....#...#.#.#...#
#####.#.###.#.###.#
#...........#.#.#.#
#####.#########.#.#
#.....#.........#.#
#########.#########
"
        .as_bytes();
        let grid = maze
            .chunks_exact(SIZE + 1)
            .map(|line| {
                line.iter()
                    .take(SIZE)
                    .map(|x| *x == b'.')
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>(); // technically includes the newline
        let ans = solve_mundane(
            dir_as_mundane_pos(Dir::Left),
            dir_as_mundane_pos(Dir::Right),
            &grid,
        );
        // display_grid(&grid);
        assert_eq!(ans.unwrap().get(), 35);
    }

    #[bench]
    fn the_thing(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(input), 883281830313354);
        b.iter(|| solve(input));
    }
}
