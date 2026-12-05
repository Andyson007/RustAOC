#![feature(test)]
extern crate test;
use std::collections::HashSet;

use day_05::parse;

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    let ops = parse(input);
    let mut curr = HashSet::from([0]);
    let mut total = HashSet::from([0]);
    for i in 0..3 {
        let mut next = HashSet::new();
        for x in curr {
            for op in &ops {
                next.insert(op.apply_unchecked(x));
                total.insert(op.apply_unchecked(x));
            }
        }
        curr = next;
    }
    total.iter().sum()
}
#[cfg(test)]
mod tests {
    use test::{Bencher, black_box};

    use crate::solve;

    #[test]
    fn example() {
        let ans = solve(r"[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(ans, 4268)
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        b.iter(|| solve(input));
    }
}
