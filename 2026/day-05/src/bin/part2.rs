#![feature(test)]
extern crate test;
use std::hint::black_box;

use day_05::parse;

fn main() {
    for i in 0..10000 {
        let input = include_str!("../../input");
        let ans = solve(input);
        black_box(ans);
        // println!("{ans}")
    }
}

pub fn solve(input: &str) -> usize {
    let ops = parse(input);
    let mut reached = [false; 10000];
    reached[0] = true;
    let mut todo = vec![0];
    let mut sum = 0;
    while let Some(x) = todo.pop() {
        for op in &ops {
            let Some(val) = op.apply(x) else {
                continue;
            };
            if !reached[val] {
                reached[val] = true;
                todo.push(val);
                sum += val;
            }
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use crate::{solve, test};
    use test::{Bencher, black_box};

    #[test]
    fn example() {
        let ans = solve(r"[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(ans, 35332647)
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        b.iter(|| solve(input));
    }
}
