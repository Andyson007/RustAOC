#![feature(likely_unlikely)]
#![feature(test)]

extern crate test;
use std::{
    cmp::min,
    collections::{HashMap, hash_map::Entry},
    fmt::{Debug, Display},
    hint::likely,
    iter,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

fn main() {
    for i in 0..100 {
        let ans = solve(include_str!("../../input"));
        println!("{},{}", ans.x, ans.y);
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
    x: Fraction,
    y: Fraction,
}

impl Pos {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            x: (x as isize).into(),
            y: (y as isize).into(),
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

impl Mul<Fraction> for Pos {
    type Output = Self;

    fn mul(self, rhs: Fraction) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Pos {
    pub fn parse(raw: &str) -> Self {
        let (x, y) = raw.split_once(',').unwrap();
        Self {
            x: x.parse::<isize>().unwrap().into(),
            y: y.parse::<isize>().unwrap().into(),
        }
    }
}

/// Represents num/denom
#[derive(Clone, Copy)]
struct Fraction {
    num: isize,
    denom: usize,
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

impl Neg for Fraction {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            num: -self.num,
            denom: self.denom,
        }
    }
}

impl Fraction {
    pub fn reduced(self) -> Self {
        let gcd = gcd(self.num.unsigned_abs(), self.denom);
        Self {
            num: self.num / gcd as isize,
            denom: self.denom / gcd,
        }
    }

    pub fn inverse(self) -> Self {
        let is_negative = self.num.is_negative();
        assert_ne!(self.num, 0);
        Self {
            num: self.denom as isize * if is_negative { -1 } else { 1 },
            denom: self.num.unsigned_abs(),
        }
    }
}

impl PartialEq for Fraction {
    fn eq(&self, other: &Self) -> bool {
        self.num == other.num && self.denom == other.denom
    }
}

impl Eq for Fraction {}

impl From<isize> for Fraction {
    fn from(value: isize) -> Self {
        Self {
            num: value,
            denom: 1,
        }
    }
}

impl Display for Fraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.denom == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.denom)
        }
    }
}

impl Debug for Fraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        <Self as Display>::fmt(self, f)
    }
}

impl Default for Fraction {
    fn default() -> Self {
        Self { num: 0, denom: 1 }
    }
}

impl Add for Fraction {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            num: self.num * rhs.denom as isize + rhs.num * self.denom as isize,
            denom: self.denom * rhs.denom,
        }
        .reduced()
    }
}

impl AddAssign for Fraction {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Fraction {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self + (-rhs)
    }
}

impl SubAssign for Fraction {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for Fraction {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            num: self.num * rhs.num,
            denom: self.denom * rhs.denom,
        }
        .reduced()
    }
}

impl MulAssign for Fraction {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs
    }
}

impl DivAssign for Fraction {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl Div for Fraction {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        let is_positive = self.num.is_negative() == rhs.num.is_negative();
        Self {
            num: (self.num.unsigned_abs() * rhs.denom) as isize * if is_positive { 1 } else { -1 },
            denom: self.denom * rhs.num.unsigned_abs(),
        }
        .reduced()
    }
}

#[derive(Debug, Clone)]
struct Row<T> {
    row: Vec<Fraction>,
    ans: T,
}

impl<T> Row<T> {
    fn new<I>(values: I, ans: T) -> Self
    where
        I: IntoIterator<Item = (usize, isize)>,
    {
        let mut ret_row = Vec::with_capacity(2048);
        for val in values {
            ret_row.extend(iter::repeat_n(
                Fraction::default(),
                (val.0 + 1).saturating_sub(ret_row.len()),
            ));
            ret_row[val.0] = val.1.into();
        }
        Self { row: ret_row, ans }
    }

    pub fn width(&self) -> usize {
        self.row.len()
    }

    pub fn extend_to_width(&mut self, new_width: usize) {
        assert!(new_width >= self.width());
        self.row.extend(iter::repeat_n(
            Fraction::default(),
            new_width - self.width(),
        ));
    }

    pub fn nonzero(&self, index: usize) -> bool {
        self.row[index].num != 0
    }

    pub fn normalized(mut self) -> Self
    where
        T: Mul<Fraction, Output = T> + Copy,
    {
        self.normalize();
        self
    }

    pub fn normalize(&mut self)
    where
        T: Mul<Fraction, Output = T> + Copy,
    {
        let Some(first_nonzero) = self.row.iter().position(|x| x.num != 0) else {
            return;
        };

        let divisor = self.row[first_nonzero];
        for elem in self.row.iter_mut() {
            *elem /= divisor;
        }
        self.ans = self.ans * divisor.inverse();
    }

    pub fn zero_column_with(&mut self, column: usize, reference: &Self)
    where
        T: Mul<Fraction, Output = T> + SubAssign + Copy,
    {
        let mult = self.row[column] / reference.row[column];
        if mult.num == 0 {
            return;
        }

        for i in 0..self.row.len() {
            if likely(reference.row[i].num == 0) {
                continue;
            }
            self.row[i] -= reference.row[i] * mult;
        }
        self.ans -= reference.ans * mult;
    }
}

#[derive(Debug)]
struct UpperTriangularMatrix<T> {
    rows: Vec<Row<T>>,
}

impl<T> UpperTriangularMatrix<T> {
    pub fn new(mut matrix: Matrix<T>) -> Self
    where
        T: Mul<Fraction, Output = T> + SubAssign + Copy + Debug,
    {
        let mut triangularmatrix = Vec::new();
        for i in 0..matrix.width() {
            let Some(new_row) = matrix.rows.iter().position(|x| x.nonzero(i)) else {
                continue;
            };

            let next = matrix.rows.swap_remove(new_row).normalized();
            matrix.zero_column_with(i, &next);
            triangularmatrix.push(next);
        }
        Self {
            rows: triangularmatrix,
        }
    }

    pub fn get(&self, idx: usize) -> Option<T>
    where
        T: Clone + Mul<Fraction, Output = T> + SubAssign + Copy,
    {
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
        Some(curr.ans)
    }
}

struct Matrix<T> {
    /// invariant: all rows have the same width
    rows: Vec<Row<T>>,
}

impl<T> Matrix<T> {
    pub fn width(&self) -> usize {
        self.rows[0].width()
    }

    pub fn new(rows: Vec<Row<T>>) -> Self {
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

    pub fn zero_column_with(&mut self, i: usize, reference: &Row<T>)
    where
        T: Mul<Fraction, Output = T> + SubAssign + Copy,
    {
        for row in self.rows.iter_mut() {
            row.zero_column_with(i, reference)
        }
    }
}

struct MatrixBuilder<'a, T> {
    rows: Vec<Row<T>>,
    lookup: IndexLookup<'a>,
}

impl<'a, T: Default> MatrixBuilder<'a, T> {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            lookup: IndexLookup::new(),
        }
    }

    pub fn commit_upper_triangular(self) -> UpperTriangularMatrix<T>
    where
        T: Mul<Fraction, Output = T> + SubAssign + Copy + Debug,
    {
        UpperTriangularMatrix::new(Matrix::new(self.rows))
    }

    pub fn add_between(&mut self, a_name: &'a str, b_name: &'a str, mid_name: &'a str) {
        let a = self.lookup.get(a_name);
        let b = self.lookup.get(b_name);
        let mid = self.lookup.get(mid_name);
        let row = Row::new([(a, -2), (b, 1), (mid, 1)], Default::default());
        self.rows.push(row);
    }

    pub fn add_exact(&mut self, a_name: &'a str, pos: T) {
        let a = self.lookup.get(a_name);
        let row = Row::new([(a, 1)], pos);
        self.rows.push(row);
    }

    pub fn add_relative(&mut self, a_name: &'a str, b_name: &'a str, pos: T) {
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
