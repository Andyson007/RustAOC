use std::ops::{RangeFrom, RangeFull, RangeTo};
use std::fmt::Debug;

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> isize {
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

        let acc_mul = if op == "-" && b == "acc" { -1 } else { 1 };
        Entry {
            acc_mul,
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
    parsed.fold(2026, |acc, curr| {
        eprintln!("{acc} {curr:?} {}", curr.condition.contains(acc));
        if curr.condition.contains(acc) {
            curr.offset + curr.acc_mul * acc
        } else {
            acc
        }
    })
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
