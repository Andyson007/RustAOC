#![feature(test)]
extern crate test;

use day_12::queue::Queue;
use std::hint::black_box;
use std::num::NonZeroU64;
use std::ops::Neg;
use std::{
    fmt::Display,
    ops::{Add, Index, IndexMut},
};

const SIZE: usize = 19;

fn main() {
    for _ in 0..1000 {
        let input = black_box(include_str!("../../input"));
        let ans = solve(input);
        black_box(ans);
    }
}

pub fn solve(input: &str) -> u64 {
    let (keys, rec, mut mundane) = parse(input);
    for _ in 0..9 {
        let mut next_mundane = [const { None }; 256];
        for key in &keys {
            let next_lookup = get_next_lookup(rec[*key].as_ref().unwrap(), &mundane);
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
    [Option<[[u8; SIZE]; SIZE]>; 256],
    [Option<[[Option<NonZeroU64>; 4]; 4]>; 256],
) {
    let mut rec = [const { None }; 256];
    let mut lookup = [const { None }; 256];
    let mut keys = Vec::new();
    for chunk in input.as_bytes().chunks(14 + (SIZE + 1) * SIZE * 2) {
        let name = chunk[6];
        let r_maze = &chunk[11..][..(SIZE + 1) * SIZE];
        let m_maze = &chunk[12 + (SIZE + 1) * SIZE..][..(SIZE + 1) * SIZE];
        rec[name as usize] = Some(parse_recursive(r_maze));
        lookup[name as usize] = Some(parse_mundane(m_maze));
        keys.push(name as usize);
    }
    (keys, rec, lookup)
}

fn get_next_lookup(
    lettergrid: &[[u8; SIZE]; SIZE],
    lookup: &[Option<[[Option<NonZeroU64>; 4]; 4]>; 256],
) -> [[Option<NonZeroU64>; 4]; 4] {
    match solve_simple(
        Dir::Up,
        [Dir::Down, Dir::Left, Dir::Right],
        lettergrid,
        lookup,
    ) {
        [None, None, None] => {
            match solve_simple(Dir::Down, [Dir::Left, Dir::Right], lettergrid, lookup) {
                [None, None] => {
                    let lr = solve_simple(Dir::Left, [Dir::Right], lettergrid, lookup)[0];
                    [
                        [None, None, None, None],
                        [None, None, None, None],
                        [None, None, None, lr],
                        [None, None, lr, None],
                    ]
                }
                [None, dr @ Some(_)] => [
                    [None, None, None, None],
                    [None, None, None, dr],
                    [None, None, None, None],
                    [None, dr, None, None],
                ],
                [dl @ Some(_), None] => [
                    [None, None, None, None],
                    [None, None, dl, None],
                    [None, dl, None, None],
                    [None, None, None, None],
                ],
                [dl @ Some(_), dr @ Some(_)] => {
                    let lr = solve_simple(Dir::Left, [Dir::Right], lettergrid, lookup)[0];
                    [
                        [None, None, None, None],
                        [None, None, dl, dr],
                        [None, dl, None, lr],
                        [None, dr, lr, None],
                    ]
                }
            }
        }
        [None, None, tr @ Some(_)] => {
            match solve_simple(Dir::Down, [Dir::Left], lettergrid, lookup)[0] {
                dl @ Some(_) => [
                    [None, None, None, tr],
                    [None, None, dl, None],
                    [None, dl, None, None],
                    [tr, None, None, None],
                ],
                None => [
                    [None, None, None, tr],
                    [None, None, None, None],
                    [None, None, None, None],
                    [tr, None, None, None],
                ],
            }
        }
        [None, tl @ Some(_), None] => {
            let dr = solve_simple(Dir::Down, [Dir::Right], lettergrid, lookup)[0];
            [
                [None, None, tl, None],
                [None, None, None, dr],
                [tl, None, None, None],
                [None, dr, None, None],
            ]
        }
        [None, tl @ Some(_), tr @ Some(_)] => {
            let lr = solve_simple(Dir::Left, [Dir::Right], lettergrid, lookup)[0];
            [
                [None, None, tl, tr],
                [None, None, None, None],
                [tl, None, None, lr],
                [tr, None, lr, None],
            ]
        }
        [tb @ Some(_), None, None] => [
            [None, tb, None, None],
            [tb, None, None, None],
            [None, None, None, None],
            [None, None, None, None],
        ],
        [tb @ Some(_), None, tr @ Some(_)] => {
            let br = solve_simple(Dir::Down, [Dir::Right], lettergrid, lookup)[0];
            [
                [None, tb, None, tr],
                [tb, None, None, br],
                [None, None, None, None],
                [tr, br, None, None],
            ]
        }
        [tb @ Some(_), tl @ Some(_), None] => {
            let bl = solve_simple(Dir::Down, [Dir::Left], lettergrid, lookup)[0];
            [
                [None, tb, tl, None],
                [tb, None, bl, None],
                [tl, bl, None, None],
                [None, None, None, None],
            ]
        }
        [tb @ Some(_), tl @ Some(_), tr @ Some(_)] => {
            let [bl @ Some(_), br @ Some(_)] =
                solve_simple(Dir::Down, [Dir::Left, Dir::Right], lettergrid, lookup)
            else {
                panic!()
            };
            let lr = solve_simple(Dir::Left, [Dir::Right], lettergrid, lookup)[0];
            [
                [None, tb, tl, tr],
                [tb, None, bl, br],
                [tl, bl, None, lr],
                [tr, br, lr, None],
            ]
        }
    }
}

fn solve_simple<const N: usize>(
    src_dir: Dir,
    dest_dirs: [Dir; N],
    lettergrid: &[[u8; SIZE]; SIZE],
    lookup: &[Option<[[Option<NonZeroU64>; 4]; 4]>; 256],
) -> [Option<NonZeroU64>; N] {
    let src = dir_as_mundane_pos(src_dir);
    let dests = dest_dirs.map(dir_as_mundane_pos);

    let mut heap = Queue::new();
    heap.push(
        0,
        State {
            pos: src,
            dir: -src_dir,
        },
    );
    let mut visited = [[false; SIZE]; SIZE];
    let mut ret = [None; N];
    let mut found_counter = 0;
    while let Some((dist, next)) = heap.pop() {
        if visited[next.pos.y as usize][next.pos.x as usize] {
            continue;
        }
        visited[next.pos] = true;
        let letter = lettergrid[next.pos];
        let lookup = lookup[letter as usize].unwrap()[-next.dir];
        if let Some(pos) = dests.iter().position(|x| *x == next.pos) {
            found_counter += 1;
            ret[pos] = Some(NonZeroU64::new(dist + lookup[dest_dirs[pos]].unwrap().get()).unwrap());
            if found_counter == N {
                return ret;
            }
        };
        for dir in DIRS {
            let Some(weight) = lookup[dir] else { continue };
            let Some(next_pos) = offset(next.pos, (SIZE, SIZE), dir) else {
                continue;
            };
            heap.push(weight.get() + dist, State { pos: next_pos, dir });
        }
    }
    ret
}

#[derive(Debug, PartialEq, Eq)]
struct State {
    pos: Pos,
    dir: Dir,
}

fn parse_recursive(maze: &[u8]) -> [[u8; SIZE]; SIZE] {
    *maze
        .chunks(SIZE + 1)
        .map(|row| *row[..SIZE].as_array().unwrap())
        .collect::<Vec<_>>()
        .as_array()
        .unwrap()
}

const fn dir_as_mundane_pos(dir: Dir) -> Pos {
    match dir {
        Dir::Up => Pos::new(SIZE as u8 / 2, 0),
        Dir::Down => Pos::new(SIZE as u8 / 2, SIZE as u8 - 1),
        Dir::Left => Pos::new(0, SIZE as u8 / 2),
        Dir::Right => Pos::new(SIZE as u8 - 1, SIZE as u8 / 2),
    }
}

fn parse_mundane(maze: &[u8]) -> [[Option<NonZeroU64>; 4]; 4] {
    let grid = maze
        .chunks(SIZE + 1)
        .map(|line| {
            line.iter()
                .take(SIZE)
                .map(|x| *x == b'.')
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    match solve_mundane(
        dir_as_mundane_pos(Dir::Up),
        [
            dir_as_mundane_pos(Dir::Down),
            dir_as_mundane_pos(Dir::Left),
            dir_as_mundane_pos(Dir::Right),
        ],
        &grid,
    ) {
        [None, None, None] => {
            match solve_mundane(
                dir_as_mundane_pos(Dir::Down),
                [
                    dir_as_mundane_pos(Dir::Left),
                    dir_as_mundane_pos(Dir::Right),
                ],
                &grid,
            ) {
                [None, None] => {
                    let lr = solve_mundane(
                        dir_as_mundane_pos(Dir::Left),
                        [dir_as_mundane_pos(Dir::Right)],
                        &grid,
                    )[0];
                    [
                        [None, None, None, None],
                        [None, None, None, None],
                        [None, None, None, lr],
                        [None, None, lr, None],
                    ]
                }
                [None, dr @ Some(_)] => [
                    [None, None, None, None],
                    [None, None, None, dr],
                    [None, None, None, None],
                    [None, dr, None, None],
                ],
                [dl @ Some(_), None] => [
                    [None, None, None, None],
                    [None, None, dl, None],
                    [None, dl, None, None],
                    [None, None, None, None],
                ],
                [dl @ Some(_), dr @ Some(_)] => {
                    let lr = solve_mundane(
                        dir_as_mundane_pos(Dir::Left),
                        [dir_as_mundane_pos(Dir::Right)],
                        &grid,
                    )[0];
                    [
                        [None, None, None, None],
                        [None, None, dl, dr],
                        [None, dl, None, lr],
                        [None, dr, lr, None],
                    ]
                }
            }
        }
        [None, None, tr @ Some(_)] => {
            match solve_mundane(
                dir_as_mundane_pos(Dir::Down),
                [dir_as_mundane_pos(Dir::Left)],
                &grid,
            )[0]
            {
                dl @ Some(_) => [
                    [None, None, None, tr],
                    [None, None, dl, None],
                    [None, dl, None, None],
                    [tr, None, None, None],
                ],
                None => [
                    [None, None, None, tr],
                    [None, None, None, None],
                    [None, None, None, None],
                    [tr, None, None, None],
                ],
            }
        }
        [None, tl @ Some(_), None] => {
            let dr = solve_mundane(
                dir_as_mundane_pos(Dir::Down),
                [dir_as_mundane_pos(Dir::Right)],
                &grid,
            )[0];
            [
                [None, None, tl, None],
                [None, None, None, dr],
                [tl, None, None, None],
                [None, dr, None, None],
            ]
        }
        [None, tl @ Some(_), tr @ Some(_)] => {
            let lr = solve_mundane(
                dir_as_mundane_pos(Dir::Left),
                [dir_as_mundane_pos(Dir::Right)],
                &grid,
            )[0];
            [
                [None, None, tl, tr],
                [None, None, None, None],
                [tl, None, None, lr],
                [tr, None, lr, None],
            ]
        }
        [tb @ Some(_), None, None] => [
            [None, tb, None, None],
            [tb, None, None, None],
            [None, None, None, None],
            [None, None, None, None],
        ],
        [tb @ Some(_), None, tr @ Some(_)] => {
            let br = solve_mundane(
                dir_as_mundane_pos(Dir::Down),
                [dir_as_mundane_pos(Dir::Right)],
                &grid,
            )[0];
            [
                [None, tb, None, tr],
                [tb, None, None, br],
                [None, None, None, None],
                [tr, br, None, None],
            ]
        }
        [tb @ Some(_), tl @ Some(_), None] => {
            let bl = solve_mundane(
                dir_as_mundane_pos(Dir::Down),
                [dir_as_mundane_pos(Dir::Left)],
                &grid,
            )[0];
            [
                [None, tb, tl, None],
                [tb, None, bl, None],
                [tl, bl, None, None],
                [None, None, None, None],
            ]
        }
        [tb @ Some(_), tl @ Some(_), tr @ Some(_)] => {
            let [bl @ Some(_), br @ Some(_)] = solve_mundane(
                dir_as_mundane_pos(Dir::Down),
                [
                    dir_as_mundane_pos(Dir::Left),
                    dir_as_mundane_pos(Dir::Right),
                ],
                &grid,
            ) else {
                panic!()
            };
            let lr = solve_mundane(
                dir_as_mundane_pos(Dir::Left),
                [dir_as_mundane_pos(Dir::Right)],
                &grid,
            )[0];
            [
                [None, tb, tl, tr],
                [tb, None, bl, br],
                [tl, bl, None, lr],
                [tr, br, lr, None],
            ]
        }
    }
}

fn solve_mundane<const N: usize>(
    src: Pos,
    targets: [Pos; N],
    grid: &[Vec<bool>],
) -> [Option<NonZeroU64>; N] {
    let mut curr = vec![src];
    let mut visited = [[false; SIZE]; SIZE];
    visited[src] = true;
    let mut dist = 2;
    let mut found = 0;
    let mut ret = [None; N];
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
                if visited[newpos] {
                    continue;
                }
                visited[newpos] = true;
                if let Some(x) = targets.iter().position(|x| *x == newpos) {
                    ret[x] = Some(NonZeroU64::new(dist).unwrap());
                    found += 1;
                    if found == N {
                        return ret;
                    }
                }
                next.push(newpos)
            }
        }
        dist += 1;
        curr = next;
    }
    ret
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Pos {
    x: u8,
    y: u8,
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

impl<const N: usize, const M: usize, T> IndexMut<Pos> for [[T; N]; M] {
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        self.index_mut(index.y as usize).index_mut(index.x as usize)
    }
}

impl<const N: usize, const M: usize, T> Index<Pos> for [[T; N]; M] {
    type Output = T;

    fn index(&self, index: Pos) -> &Self::Output {
        self.index(index.y as usize).index(index.x as usize)
    }
}

impl Pos {
    pub const fn new(x: u8, y: u8) -> Self {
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
        Dir::Right if x as usize != width - 1 => Pos::new(x + 1, y),
        Dir::Left if x as usize != 0 => Pos::new(x - 1, y),
        Dir::Up if y as usize != 0 => Pos::new(x, y - 1),
        Dir::Down if y as usize != height - 1 => Pos::new(x, y + 1),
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

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use test::Bencher;

    use crate::{Dir, SIZE, dir_as_mundane_pos, solve, solve_mundane};

    #[test]
    fn mundane_t() {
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
            .collect::<Vec<_>>();
        let ans = solve_mundane(
            dir_as_mundane_pos(Dir::Left),
            [dir_as_mundane_pos(Dir::Right)],
            &grid,
        )[0];
        assert_eq!(ans.unwrap().get(), 35);
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(input), 883281830313354);
        b.iter(|| solve(input));
    }
}
