#![feature(test)]
extern crate test;

use std::fmt::Debug;
use std::hint::black_box;
use std::io::Read;
use std::ops::{RangeFrom, RangeFull, RangeTo};

fn main() {
    for _ in 0..100000 {
        let input = black_box(include_str!("../../input"));
        let ans = solve(input);
        black_box(ans);
    }
    // println!("{ans}")
}

pub fn solve(input: &str) -> isize {
    input
        .as_bytes()
        .split(|x| *x == 10)
        .filter(|x| !x.is_empty())
        .fold(2026, |acc, line| {
            let mut iter = line[6..].split(|x| *x == b' ');
            let a = iter.next().unwrap();
            let op = iter.next().unwrap();
            let b = iter.next().unwrap();
            if matches!(iter.next(), Some(b"if")) {
                iter.next();
                let op = iter.next().unwrap();
                let c = iter.next().unwrap();

                match op {
                    b"<" => {
                        if acc >= parse_int(c) {
                            return acc;
                        }
                    }
                    b">" => {
                        if acc <= parse_int(c) {
                            return acc;
                        }
                    }
                    _ => unreachable!(),
                }
            };

            let is_neg = op == b"-" && b == b"acc";
            let offset = if op == b"-" && a == b"acc" {
                -parse_int(b)
            } else if a == b"acc" {
                parse_int(b)
            } else {
                parse_int(a)
            };
            if is_neg { offset - acc } else { offset + acc }
        })
}

pub fn parse_int(slice: &[u8]) -> isize {
    let mut mul = 1;
    let mut ret = 0;
    let is_negative = slice[0] == b'-';
    for b in slice
        .into_iter()
        .skip(if is_negative { 1 } else { 0 })
        .rev()
        .map(|x| *x as isize)
    {
        ret += (b ^ 48) * mul;
        mul *= 10;
    }
    if is_negative { -ret } else { ret }
}

#[derive(Debug)]
struct Entry {
    acc_mul: isize,
    offset: isize,
    condition: Range,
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

struct Range {
    start: Option<isize>,
    end: Option<isize>,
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

impl Range {
    pub fn contains(&self, value: isize) -> bool {
        self.start.is_none_or(|x| value > x) && self.end.is_none_or(|x| value < x)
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
        assert_eq!(ans, 3545);
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(input), 15206733);
        b.iter(|| solve(input));
    }
}
