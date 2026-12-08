#![feature(test)]
#![feature(trait_alias)]
extern crate test;
use std::fmt::Debug;
use std::{
    collections::{HashMap, hash_map::Entry},
    ops::{Add, Div},
};

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{},{}", ans.0, ans.1)
}

fn solve(input: &str) -> (isize, isize) {
    let mut constraints_x: Vec<Constraint<isize>> = Vec::new();
    let mut constraints_y: Vec<Constraint<isize>> = Vec::new();
    let mut indexlookup = HashMap::new();
    let mut nextindex = 0;
    for line in input.lines() {
        let mut iter = line.split_whitespace();
        let a_name = iter.next().unwrap();
        let a = match indexlookup.entry(a_name) {
            Entry::Occupied(occupied_entry) => *occupied_entry.get(),
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(nextindex);
                nextindex += 1;
                nextindex - 1
            }
        };
        iter.next(); // is

        match iter.next().unwrap() {
            "between" => {
                let b_name = iter.next().unwrap();
                let b = match indexlookup.entry(b_name) {
                    Entry::Occupied(occupied_entry) => *occupied_entry.get(),
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(nextindex);
                        nextindex += 1;
                        nextindex - 1
                    }
                };
                iter.next().unwrap(); // and
                let c_name = iter.next().unwrap();
                let c = match indexlookup.entry(c_name) {
                    Entry::Occupied(occupied_entry) => *occupied_entry.get(),
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(nextindex);
                        nextindex += 1;
                        nextindex - 1
                    }
                };
                constraints_x.push(Constraint::Between { a, b, c });
                constraints_y.push(Constraint::Between { a, b, c });
            }
            "at" => {
                let coord = iter.next().unwrap();
                let (x, y) = coord.split_once(',').unwrap();
                constraints_x.push(Constraint::Exact {
                    a,
                    v: x.parse().unwrap(),
                });
                constraints_y.push(Constraint::Exact {
                    a,
                    v: y.parse().unwrap(),
                });
            }
            coord => {
                let (x, y) = coord.split_once(',').unwrap();
                iter.next(); // from
                let b_name = iter.next().unwrap();
                let b = match indexlookup.entry(b_name) {
                    Entry::Occupied(occupied_entry) => *occupied_entry.get(),
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(nextindex);
                        nextindex += 1;
                        nextindex - 1
                    }
                };
                constraints_x.push(Constraint::Offset {
                    a,
                    b,
                    v: x.parse().unwrap(),
                });
                constraints_y.push(Constraint::Offset {
                    a,
                    b,
                    v: y.parse().unwrap(),
                });
            }
        }
    }
    let x =
        ConstraintSolver::new(constraints_x, nextindex).solve(*indexlookup.get("SHOVEL").unwrap());
    let y =
        ConstraintSolver::new(constraints_y, nextindex).solve(*indexlookup.get("SHOVEL").unwrap());
    (x, y)
}

trait Constrainable = Debug + Add + Copy + Eq + Div<isize> + Ord;

struct ConstraintSolver<T: Constrainable> {
    bounds: Vec<Bound<T>>,
    constraints: Vec<Constraint<T>>,
}

impl<T: Constrainable> ConstraintSolver<T>
where
    T: Add<Output = T> ,
    T: Div<isize, Output = T>,
{
    pub fn new(constraints: Vec<Constraint<T>>, variable_count: usize) -> Self {
        Self {
            constraints,
            bounds: vec![Bound::default(); variable_count],
        }
    }

    pub fn solve(&mut self, wanted: usize) -> T {
        while !self.bounds[wanted].is_determined() {
            self.constraints.retain(|constraint| {
                match constraint {
                    Constraint::Between { a, b, c } => {
                        let bound = (self.bounds[*b] + self.bounds[*c]) / 2isize;
                        self.bounds[*a].shrink_bound(bound);
                    }
                    Constraint::Offset { a, b, v } => {
                        let bound = self.bounds[*b] + *v;
                        self.bounds[*a].shrink_bound(bound)
                    }
                    Constraint::Exact { a, v } => self.bounds[*a].shrink(*v, *v),
                }
                !self.bounds[constraint.get_src()].is_determined()
            });
        }
        self.bounds[wanted].get_exact().unwrap()
    }
}

/// inclusive on both ends
#[derive(Clone, Copy, Debug)]
struct Bound<T> {
    lower: Option<T>,
    upper: Option<T>,
}

impl<T: Constrainable> Add for Bound<T>
where
    T: Add<Output = T>,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            lower: self.lower.zip(rhs.lower).map(|(l, r)| l + r),
            upper: self.upper.zip(rhs.upper).map(|(l, r)| l + r),
        }
    }
}

impl<T: Constrainable> Add<T> for Bound<T>
where
    T: Add<Output = T>,
{
    type Output = Self;

    fn add(self, rhs: T) -> Self::Output {
        Self {
            lower: self.lower.map(|l| l + rhs),
            upper: self.upper.map(|u| u + rhs),
        }
    }
}

impl<T: Constrainable> Div<isize> for Bound<T>
where
    T: Div<isize, Output = T>,
{
    type Output = Self;

    fn div(self, rhs: isize) -> Self::Output {
        Self {
            lower: self.lower.map(|l| l / rhs),
            upper: self.upper.map(|u| u / rhs),
        }
    }
}

impl<T: Constrainable> Default for Bound<T> {
    fn default() -> Self {
        Self {
            lower: None,
            upper: None,
        }
    }
}

impl<T: Constrainable> Bound<T> {
    pub fn is_determined(&self) -> bool {
        self.lower == self.upper && self.lower.is_some()
    }

    pub fn get_exact(&self) -> Option<T> {
        self.is_determined().then_some(self.lower.unwrap())
    }

    pub fn shrink(&mut self, l: T, u: T) {
        if self.lower.is_none_or(|x| x < l) {
            self.lower = Some(l);
        }
        if self.upper.is_none_or(|x| x > u) {
            self.upper = Some(u);
        }
    }

    pub fn shrink_bound(&mut self, other: Bound<T>) {
        if self.lower.is_none_or(|x| other.lower.is_some_and(|y| y > x)) {
            self.lower = other.lower;
        }
        if self.upper.is_none_or(|x| other.upper.is_some_and(|y| y > x)) {
            self.upper = other.upper;
        }
    }
}

#[derive(Debug)]
enum Constraint<T: Constrainable> {
    Between { a: usize, b: usize, c: usize },
    Offset { a: usize, b: usize, v: T },
    Exact { a: usize, v: T },
}

impl<T: Constrainable> Constraint<T> {
    pub fn get_src(&self) -> usize {
        match self {
            Constraint::Between { a, .. }
            | Constraint::Offset { a, .. }
            | Constraint::Exact { a, .. } => *a,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

use test::Bencher;

use crate::solve;

    #[bench]
    fn part2(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        b.iter(|| solve(input));
    }
}
