#![feature(ptr_cast_array)]
pub mod stackvec;
use std::{
    fmt::Display,
    mem::transmute,
    ops::{Add, Index, IndexMut},
};

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Pos {
    x: u8,
    y: u8,
}

pub trait BitEq {}
impl BitEq for Pos {}

impl std::hash::Hash for Pos {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.x.hash(state);
        self.y.hash(state);
    }
}

impl PartialEq for Pos {
    fn eq(&self, other: &Self) -> bool {
        unsafe { transmute::<Self, u16>(*self) == transmute::<Pos, u16>(*other) }
    }
}

impl Eq for Pos {}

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
    pub fn new(x: u8, y: u8) -> Self {
        Self { x, y }
    }

    pub fn dist(self, other: Self) -> usize {
        (self.x.abs_diff(other.x) + self.y.abs_diff(other.y)) as usize
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

pub const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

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
        Self::new(x as u8, y as u8)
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

pub fn display_dirs(dirs: &[Dir]) {
    for dir in dirs {
        eprint!("{dir}");
    }
    eprintln!();
}
