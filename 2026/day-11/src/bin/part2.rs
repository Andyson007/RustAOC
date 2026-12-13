#![feature(test)]
extern crate test;
use std::{
    fmt::Debug,
    hint::black_box,
    iter::Peekable,
    ops::{Add, AddAssign, Not, RangeFrom, RangeFull, RangeTo},
};

fn main() {
    for _ in 0..100000 {
        let input = black_box(include_str!("../../input"));
        let ans = solve(input);
        black_box(ans);
        // println!("{ans}")
    }
}

pub fn solve(input: &str) -> usize {
    let parsed = input.lines().map(|line| {
        let mut iter = line.split_whitespace();
        assert_eq!(iter.next(), Some("acc"));
        assert_eq!(iter.next(), Some("="));
        let a = iter.next().unwrap();
        let op = iter.next().unwrap();
        let b = iter.next().unwrap();
        let condition = if matches!(iter.next(), Some("if")) {
            assert_eq!(iter.next(), Some("acc"));
            let op = iter.next().unwrap();
            let c = iter.next().unwrap();

            match op {
                "<" => (..(c.parse().unwrap())).into(),
                ">" => ((c.parse().unwrap())..).into(),
                _ => unreachable!(),
            }
        } else {
            (..).into()
        };

        let acc_neg = op == "-" && b == "acc";
        Entry {
            acc_neg,
            offset: if op == "-" && a == "acc" {
                -b.parse::<isize>().unwrap()
            } else if a == "acc" {
                b.parse::<isize>().unwrap()
            } else {
                a.parse().unwrap()
            },
            condition,
        }
    });
    let mut ranges = Ranges::new();
    for Entry {
        acc_neg,
        offset,
        condition,
    } in parsed
    {
        match condition {
            Range {
                start: None,
                end: Some(x),
            } => ranges.map_below(offset, x, acc_neg),
            Range {
                start: Some(x),
                end: None,
            } => ranges.map_above(offset, x, acc_neg),
            Range {
                start: None,
                end: None,
            } => ranges.map(offset, acc_neg),
            x => unreachable!("{x:?}"),
        }
    }
    ranges.query(2026)
}

#[derive(Debug)]
struct Entry {
    acc_neg: bool,
    offset: isize,
    condition: Range,
}

#[derive(Debug)]
struct Ranges {
    data: Vec<(usize, Range)>,
}

impl Ranges {
    pub fn new() -> Self {
        Self {
            data: vec![(1, Range::from(..))],
        }
    }

    pub fn negate(data: Vec<(usize, Range)>) -> Vec<(usize, Range)> {
        let mut next = Vec::with_capacity(data.capacity());
        for (count, range) in data.into_iter().rev() {
            next.push((
                count,
                Range {
                    start: range.end.map(|x| -x + 1),
                    end: range.start.map(|x| -x + 1),
                },
            ));
        }
        next
    }

    pub fn map(&mut self, mut offset: isize, negate: bool) {
        if negate {
            offset *= -1;
        }
        for entry in self.data.iter_mut() {
            entry.1 += offset;
        }
        if negate {
            self.data = Self::negate(self.data.clone());
        }
    }

    pub fn map_below(&mut self, mut offset: isize, cutoff: isize, negate: bool) {
        // instead of calculating (offset - values) calculate -(values-offset)
        if negate {
            offset *= -1;
        }
        let pos = self.data.iter().position(|x| x.1.contains(cutoff)).unwrap();
        let (prev, next) = self.data[pos].1.split(cutoff);
        let count = self.data[pos].0;
        let mut top = self.data.split_off(pos + 1);
        top.insert(0, (count, next));
        *self.data.last_mut().unwrap() = (count, prev);
        for entry in self.data.iter_mut() {
            entry.1 += offset;
        }

        self.data = Self::merge(
            if negate {
                Self::negate(self.data.clone())
            } else {
                self.data.clone()
            },
            top,
        );
    }

    pub fn map_above(&mut self, mut offset: isize, cutoff: isize, negate: bool) {
        if negate {
            offset *= -1;
        }
        let pos = self
            .data
            .iter()
            .position(|x| x.1.contains(cutoff + 1))
            .unwrap();
        let (prev, next) = self.data[pos].1.split(cutoff + 1);
        let count = self.data[pos].0;
        let mut top = self.data.split_off(pos + 1);
        top.insert(0, (count, next));
        *self.data.last_mut().unwrap() = (count, prev);
        for entry in top.iter_mut() {
            entry.1 += offset;
        }
        self.data = Self::merge(
            self.data.clone(),
            if negate { Self::negate(top) } else { top },
        );
    }

    fn merge(mut a: Vec<(usize, Range)>, mut b: Vec<(usize, Range)>) -> Vec<(usize, Range)> {
        Self::normalize(&mut a);
        Self::normalize(&mut b);
        let split_points_a = merge_iter(
            a.iter().skip(1).map(|x| x.1.start.unwrap()),
            b.iter().skip(1).map(|x| x.1.start.unwrap()),
        );
        let split_points_b = merge_iter(
            a.iter().skip(1).map(|x| x.1.start.unwrap()),
            b.iter().skip(1).map(|x| x.1.start.unwrap()),
        );

        let a_vec = split_by_points(a.clone(), split_points_a.into_iter());
        let b_vec = split_by_points(b.clone(), split_points_b.into_iter());

        a_vec
            .into_iter()
            .zip(b_vec)
            .filter_map(|(a, b)| {
                debug_assert_eq!(a.1, b.1);
                a.1.is_empty().not().then_some((a.0 + b.0, a.1))
            })
            .collect()
    }

    fn normalize(x: &mut Vec<(usize, Range)>) {
        if x.is_empty() {
            *x = vec![(0, Range::from(..))];
            return;
        }
        if let Some(start) = x.first().unwrap().1.start {
            x.insert(0, (0, Range::from(..start)));
        }

        if let Some(end) = x.last().unwrap().1.end {
            x.push((0, Range::from(end..)));
        }
    }

    pub fn query(&self, value: isize) -> usize {
        self.data.iter().find(|x| x.1.contains(value)).unwrap().0
    }
}

fn merge_iter<I, J, T>(a: I, b: J) -> MergeIter<I, J, I::Item>
where
    I: Iterator<Item = T>,
    J: Iterator<Item = T>,
    T: Ord,
{
    MergeIter {
        a: a.peekable(),
        b: b.peekable(),
    }
}

struct MergeIter<I, J, T>
where
    I: Iterator<Item = T>,
    J: Iterator<Item = T>,
    T: Ord,
{
    a: Peekable<I>,
    b: Peekable<J>,
}

impl<I, J, T> Iterator for MergeIter<I, J, T>
where
    I: Iterator<Item = T>,
    J: Iterator<Item = T>,
    T: Ord + Debug,
{
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        match (self.a.peek(), self.b.peek()) {
            (None, None) => None,
            (None, Some(_)) => self.b.next(),
            (Some(_), None) => self.a.next(),
            (Some(a), Some(b)) => {
                if a < b {
                    self.a.next()
                } else {
                    self.b.next()
                }
            }
        }
    }
}

fn split_by_points(
    data: Vec<(usize, Range)>,
    points: impl Iterator<Item = isize>,
) -> impl Iterator<Item = (usize, Range)> {
    let mut iter = data.into_iter();
    let mut cmp_iter = points.into_iter();

    let cmp = cmp_iter.next().unwrap();
    let curr = iter.next().unwrap();
    SplitByPoints {
        cmp_iter,
        iter,
        cmp,
        curr,
    }
}

struct SplitByPoints<I, J>
where
    I: Iterator<Item = isize>,
    J: Iterator<Item = (usize, Range)>,
{
    cmp_iter: I,
    iter: J,
    cmp: isize,
    curr: (usize, Range),
}

impl<I, J> Iterator for SplitByPoints<I, J>
where
    I: Iterator<Item = isize>,
    J: Iterator<Item = (usize, Range)>,
{
    type Item = (usize, Range);

    fn next(&mut self) -> Option<Self::Item> {
        if self.curr.1.is_empty() {
            let next = self.iter.next()?;
            self.curr = next;
        }
        if self.curr.1.start.is_some_and(|x| x == self.cmp) {
            let next = self.cmp_iter.next()?;
            self.cmp = next;
        }
        let (a, b) = self.curr.1.split(self.cmp);
        self.curr.1 = b;
        Some((self.curr.0, a))
    }
}

#[derive(Copy, Clone, PartialEq)]
struct Range {
    // inclusive
    start: Option<isize>,
    // exclusive
    end: Option<isize>,
}

impl Range {
    pub fn split(self, cutoff: isize) -> (Self, Self) {
        (
            Self {
                start: self.start,
                end: Some(cutoff),
            },
            Self {
                start: Some(cutoff),
                end: self.end,
            },
        )
    }
    pub fn is_empty(self) -> bool {
        let Some((start, end)) = self.start.zip(self.end) else {
            return false;
        };
        start >= end
    }

    pub fn contains(&self, value: isize) -> bool {
        self.start.is_none_or(|x| value >= x) && self.end.is_none_or(|x| value < x)
    }
}

impl Debug for Range {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "{}..{}",
            self.start.map(|x| x.to_string()).unwrap_or("".to_string()),
            self.end.map(|x| x.to_string()).unwrap_or("".to_string()),
        ))
    }
}

impl From<RangeFrom<isize>> for Range {
    fn from(value: RangeFrom<isize>) -> Self {
        Self {
            start: Some(value.start),
            end: None,
        }
    }
}

impl From<RangeTo<isize>> for Range {
    fn from(value: RangeTo<isize>) -> Self {
        Self {
            start: None,
            end: Some(value.end),
        }
    }
}

impl From<RangeFull> for Range {
    fn from(_: RangeFull) -> Self {
        Self {
            start: None,
            end: None,
        }
    }
}

impl Add<isize> for Range {
    type Output = Self;

    fn add(self, rhs: isize) -> Self::Output {
        Self {
            start: self.start.map(|x| x + rhs),
            end: self.end.map(|x| x + rhs),
        }
    }
}

impl AddAssign<isize> for Range {
    fn add_assign(&mut self, rhs: isize) {
        if let Some(start) = self.start.as_mut() {
            *start += rhs;
        }
        if let Some(end) = self.end.as_mut() {
            *end += rhs;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::solve;
    use test::{Bencher, black_box};

    #[test]
    fn example() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let ans = solve(input);
        assert_eq!(ans, 40);
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(input), 134650287810228);
        b.iter(|| solve(input));
    }
}
