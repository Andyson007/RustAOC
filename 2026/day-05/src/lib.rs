#![feature(test)]

use std::hint::assert_unchecked;
extern crate test;

pub fn parse(input: &str) -> Vec<Op> {
    input
        .split_whitespace()
        .map(|x| {
            let stripped = x.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
            match stripped {
                x if x.len() == 1 => {
                    let val: usize = x.parse().unwrap();
                    Op::Add(val)
                }
                x if x.len() == 2 => {
                    let val: usize = x.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    match x.chars().next().unwrap() {
                        '*' => Op::Mul(val),
                        '/' => Op::create_divide(val),
                        _ => unreachable!(),
                    }
                }
                "oct" => Op::Octal,
                "bksp" => Op::create_divide(10),
                x => {
                    let mut iter = x.chars();
                    let a: usize = iter.next().unwrap().to_digit(10).unwrap() as usize;
                    assert_eq!(iter.next(), Some('-'));
                    assert_eq!(iter.next(), Some('>'));
                    let b: usize = iter.next().unwrap().to_digit(10).unwrap() as usize;
                    debug_assert_eq!(iter.next(), None);
                    Op::Replace(a, b)
                }
            }
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub enum Op {
    Add(usize),
    Mul(usize),
    Replace(usize, usize),
    Divide(usize),
    Octal,
}

impl Op {
    pub fn apply_unchecked(&self, val: usize) -> usize {
        let ret: usize = match self {
            Op::Add(x) => 10 * val + x,
            Op::Mul(x) => val * x,
            Op::Divide(x) => val / x,
            Op::Replace(a, b) => {
                if val == 0 {
                    if *a == 0 { *b } else { 0 }
                } else {
                    let ans = [
                        val % 10,
                        (val / 10) % 10,
                        (val / 100) % 10,
                        (val / 1000) % 10,
                    ]
                    .map(|x| if x == *a { *b } else { x });
                    ans[0] + 10 * ans[1] + 100 * ans[2] + 1000 * ans[3]
                }
            }
            Op::Octal => {
                let mut x = 1;
                let mut val = val;
                let mut sum = 0;
                while val != 0 {
                    sum += (val % 0o10) * x;
                    val /= 0o10;
                    x *= 10;
                }
                sum
            }
        };
        ret
    }

    pub fn apply(&self, val: usize) -> Option<usize> {
        unsafe { assert_unchecked(val < 10000) }; // 30µs gain
        let ret: usize = match self {
            Op::Add(x) => 10 * val + x,
            Op::Mul(x) => val * x,
            Op::Divide(x) => val / x,
            Op::Replace(a, b) => {
                if val == 0 {
                    if *a == 0 { *b } else { 0 }
                } else {
                    let ans = [
                        val % 10,
                        (val / 10) % 10,
                        (val / 100) % 10,
                        (val / 1000) % 10,
                    ]
                    .map(|x| if x == *a { *b } else { x });
                    ans[0] + 10 * ans[1] + 100 * ans[2] + 1000 * ans[3]
                }
            }
            Op::Octal => {
                if val >= 0o10000 {
                    return None;
                }
                val % 0o10
                    + ((val / 0o10) % 0o10) * 10
                    + ((val / 0o100) % 0o10) * 100
                    + ((val / 0o1000) % 0o10) * 1000
            }
        };
        (ret < 10000).then_some(ret)
    }

    pub fn create_divide(val: usize) -> Self {
        Self::Divide(val)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Op, parse, test};
    use test::{Bencher, black_box};

    #[test]
    fn parse_test() {
        let ans = parse(r"[9] [*9] [/2] [1->9] [oct] [bksp]");
        eprintln!("{ans:?}");
        assert!(ans.len() == 6);
        assert!(
            ans.iter()
                .zip(vec![
                    Op::Add(9),
                    Op::Mul(9),
                    Op::Divide(2),
                    Op::Replace(1, 9),
                    Op::Octal,
                    Op::Divide(10),
                ])
                .all(|(x, y)| *x == y)
        );
    }

    #[bench]
    fn parse_bench(b: &mut Bencher) {
        let input = black_box(include_str!("../input"));
        b.iter(|| parse(input));
    }
}
