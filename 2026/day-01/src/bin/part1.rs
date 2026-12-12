#![feature(test)]
extern crate test;
use std::collections::HashMap;

fn main() {
    let ans = solve(parse(include_str!("../../input")));
    println!("{ans}")
}

fn parse(input: &str) -> impl Iterator<Item = usize> {
    input.lines().map(|x| x.parse().unwrap())
}

pub fn solve(iter: impl Iterator<Item = usize>) -> usize {
    let mut counts = HashMap::new();
    for line in iter {
        *counts.entry(line).or_insert(0) += 1;
    }
    let mut arr = counts.iter().collect::<Vec<_>>();
    arr.sort_by_key(|x| x.1);
    arr.reverse();
    println!("{arr:?}");

    arr[0].0 * arr[1].0 * arr[2].0
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use test::Bencher;

    use crate::{parse, solve};

    #[bench]
    fn part1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(parse(input)), 99912526);
        b.iter(|| solve(parse(input)));
    }
}
