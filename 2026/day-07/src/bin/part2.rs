#![feature(test)]

extern crate test;
use std::{
    cmp::min,
    collections::{HashMap, hash_map::Entry},
    fmt::Debug,
    iter,
    ops::{Add, Div, Mul, Neg, Sub, SubAssign},
};

fn main() {
    for i in 0..10000 {
        let ans = solve(include_str!("../../input"));
        // println!("{},{}", ans.x, ans.y);
    }
}

fn solve(input: &str) -> Pos {
    let mut builder = MatrixBuilder::new();
    for line in input.lines() {
        let mut iter = line.split_whitespace();
        let a_name = iter.next().unwrap();
        iter.next(); // is

        match iter.next().unwrap() {
            "between" => {
                let b_name = iter.next().unwrap();
                iter.next().unwrap(); // and
                let c_name = iter.next().unwrap();
                builder.add_between(a_name, b_name, c_name);
            }
            "at" => {
                let coord = iter.next().unwrap();
                builder.add_exact(a_name, Pos::parse(coord));
            }
            coord => {
                iter.next(); // from
                let b_name = iter.next().unwrap();
                builder.add_relative(a_name, b_name, Pos::parse(coord));
            }
        }
    }
    let idx = *builder.lookup.lookup.get("X").unwrap();
    let matrix = builder.commit_upper_triangular();
    matrix.get(idx).unwrap()
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
struct Pos {
    x: isize,
    y: isize,
}

impl Pos {
    #[allow(unused)]
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

impl Div<isize> for Pos {
    type Output = Self;

    fn div(self, rhs: isize) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Mul<isize> for Pos {
    type Output = Self;

    fn mul(self, rhs: isize) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Add for Pos {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Neg for Pos {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Sub for Pos {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self + (-rhs)
    }
}

impl SubAssign for Pos {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Pos {
    pub fn parse(raw: &str) -> Self {
        let (x, y) = raw.split_once(',').unwrap();
        Self {
            x: x.parse::<isize>().unwrap(),
            y: y.parse::<isize>().unwrap(),
        }
    }
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    if a == 0 {
        return b;
    };
    if b == 0 {
        return a;
    };

    let mut az = a.trailing_zeros();
    let bz = b.trailing_zeros();
    let shift = min(az, bz);
    b >>= bz;

    while a != 0 {
        a >>= az;
        let diff = b as isize - a as isize;
        az = diff.trailing_zeros();
        b = min(a, b);
        a = diff.unsigned_abs()
    }

    b << shift
}

#[derive(Debug, Clone)]
struct Row {
    row: Vec<isize>,
    ans: Pos,
}

impl Row {
    fn new<I>(values: I, ans: Pos) -> Self
    where
        I: IntoIterator<Item = (usize, isize)>,
    {
        let mut ret_row = Vec::new();
        for val in values {
            ret_row.extend(iter::repeat_n(0, (val.0 + 1).saturating_sub(ret_row.len())));
            ret_row[val.0] = val.1;
        }
        Self { row: ret_row, ans }
    }

    pub fn width(&self) -> usize {
        self.row.len()
    }

    pub fn extend_to_width(&mut self, new_width: usize) {
        assert!(new_width >= self.width());
        self.row.extend(iter::repeat_n(0, new_width - self.width()));
    }

    pub fn nonzero(&self, index: usize) -> bool {
        self.row[index] != 0
    }

    pub fn zero_column_with(&mut self, column: usize, reference: &Self) {
        let self_val_unmod = self.row[column];
        let ref_val_unmod = reference.row[column];

        if self_val_unmod == 0 {
            return;
        }

        let gcd = gcd(self_val_unmod.unsigned_abs(), ref_val_unmod.unsigned_abs()) as isize;
        let self_val = self_val_unmod / gcd;
        let ref_val = ref_val_unmod / gcd;

        for i in 0..self.row.len() {
            self.row[i] = self.row[i] * ref_val - reference.row[i] * self_val;
        }
        self.ans = self.ans * ref_val - reference.ans * self_val;
    }
}

#[derive(Debug)]
struct UpperTriangularMatrix {
    rows: Vec<Row>,
}

impl UpperTriangularMatrix {
    pub fn new(mut matrix: Matrix) -> Self {
        let mut triangularmatrix = Vec::new();
        for i in 0..matrix.width() {
            let Some(new_row) = matrix.rows.iter().position(|x| x.nonzero(i)) else {
                continue;
            };

            let next = matrix.rows.swap_remove(new_row);
            matrix.zero_column_with(i, &next);
            triangularmatrix.push(next);
        }
        Self {
            rows: triangularmatrix,
        }
    }

    pub fn get(&self, idx: usize) -> Option<Pos> {
        let mut iter = self.rows.iter().rev();
        let mut curr = loop {
            let elem = iter.next()?;

            if elem.nonzero(idx) {
                break (*elem).clone();
            }
        };
        for i in idx + 1..self.rows[0].width() {
            if curr.nonzero(i) {
                for elem in self.rows.iter().rev() {
                    if elem.nonzero(i) {
                        curr.zero_column_with(i, elem);
                    }
                }
            }
        }
        Some(curr.ans / curr.row[idx])
    }
}

struct Matrix {
    /// invariant: all rows have the same width
    rows: Vec<Row>,
}

impl Matrix {
    pub fn width(&self) -> usize {
        self.rows[0].width()
    }

    pub fn new(rows: Vec<Row>) -> Self {
        let width = rows.iter().map(|x| x.width()).max().unwrap();
        Self {
            rows: rows
                .into_iter()
                .map(|mut x| {
                    x.extend_to_width(width);
                    x
                })
                .collect(),
        }
    }

    pub fn zero_column_with(&mut self, i: usize, reference: &Row) {
        for row in self.rows.iter_mut() {
            row.zero_column_with(i, reference)
        }
    }
}

struct MatrixBuilder<'a> {
    rows: Vec<Row>,
    lookup: IndexLookup<'a>,
}

impl<'a> MatrixBuilder<'a> {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            lookup: IndexLookup::new(),
        }
    }

    pub fn commit_upper_triangular(self) -> UpperTriangularMatrix {
        UpperTriangularMatrix::new(Matrix::new(self.rows))
    }

    pub fn add_between(&mut self, a_name: &'a str, b_name: &'a str, mid_name: &'a str) {
        let a = self.lookup.get(a_name);
        let b = self.lookup.get(b_name);
        let mid = self.lookup.get(mid_name);
        let row = Row::new([(a, -2), (b, 1), (mid, 1)], Default::default());
        self.rows.push(row);
    }

    pub fn add_exact(&mut self, a_name: &'a str, pos: Pos) {
        let a = self.lookup.get(a_name);
        let row = Row::new([(a, 1)], pos);
        self.rows.push(row);
    }

    pub fn add_relative(&mut self, a_name: &'a str, b_name: &'a str, pos: Pos) {
        let a = self.lookup.get(a_name);
        let b = self.lookup.get(b_name);
        let row = Row::new([(a, 1), (b, -1)], pos);
        self.rows.push(row);
    }
}

struct IndexLookup<'a> {
    lookup: HashMap<&'a str, usize>,
    next: usize,
}

impl<'a> IndexLookup<'a> {
    pub fn new() -> Self {
        Self {
            lookup: HashMap::new(),
            next: 0,
        }
    }

    pub fn get(&mut self, name: &'a str) -> usize {
        match self.lookup.entry(name) {
            Entry::Occupied(occupied_entry) => *occupied_entry.get(),
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(self.next);
                self.next += 1;
                self.next - 1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;
    use test::Bencher;

    use crate::{Pos, solve};

    #[bench]
    fn part2(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(input), Pos::new(17145, 11085));
        b.iter(|| solve(input));
    }
}
