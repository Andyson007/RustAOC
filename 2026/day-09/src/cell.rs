use std::{
    fmt::Display,
    iter,
    mem::transmute,
    ops::{Add, Index, IndexMut, Neg},
};

#[derive(Clone, Copy, Debug)]
pub enum Dir {
    Right,
    Left,
    Up,
    Down,
}

pub const DIRS: [Dir; 4] = [Dir::Right, Dir::Left, Dir::Up, Dir::Down];

pub fn offset(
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
pub struct Cell(u8);

impl Cell {
    #[allow(unused)]
    fn display_unpretty(&self) -> String {
        let mut curr = self.0;
        format!(
            "{:?}",
            ["Horizontal", "Vertical", "TL", "TR", "BR", "BL"]
                .iter()
                .zip(iter::from_fn(|| {
                    let prev = curr;
                    curr >>= 1;
                    Some(prev % 2 == 1)
                }))
                .filter_map(|(x, c)| c.then_some(x))
                .collect::<Vec<_>>()
        )
    }

    pub fn is_obstacle(self) -> bool {
        self.0 == 0
    }

    pub fn is_determined(self) -> bool {
        self.0.count_ones() <= 1
    }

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
            _ => 0,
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

pub fn force_border(grid: &mut [Vec<Cell>]) {
    let width = grid[0].len();
    let height = grid.len();

    for i in 0..width {
        grid[0][i].make_impossible(Dir::Up);
        grid[height - 1][i].make_impossible(Dir::Down);
    }
    for row in grid {
        row[0].make_impossible(Dir::Left);
        row[width - 1].make_impossible(Dir::Right);
    }
}

pub fn mark_obstacles(grid: &mut [Vec<Cell>]) {
    let width = grid[0].len();
    let height = grid.len();
    for y in 0..height {
        for x in 0..width {
            if grid[y][x].is_obstacle() {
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

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Pos {
    pub x: u8,
    pub y: u8,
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
