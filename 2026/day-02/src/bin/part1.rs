#![feature(test)]
extern crate test;

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    let mut indices = [0; 26];
    indices[(b'r' - b'a') as usize] = 0;
    indices[(b'o' - b'a') as usize] = 1;
    indices[(b'y' - b'a') as usize] = 2;
    indices[(b'g' - b'a') as usize] = 3;
    indices[(b'b' - b'a') as usize] = 4;
    indices[(b'v' - b'a') as usize] = 5;
    let mut prev = 0;
    let mut dist = 0;
    for x in input.lines().next().unwrap().bytes() {
        let next = indices[(x - b'a') as usize];
        let diff = ((next + 5 - prev) % 6) + 1;
        dist += diff;
        prev = next;
    }
    dist
}

#[cfg(test)]
mod tests {
    use crate::solve;
    use std::hint::black_box;
    use test::Bencher;

    #[test]
    fn example() {
        assert_eq!(solve(r"obbvb"), 16);
        assert_eq!(solve(r"roygbv"), 11);
        assert_eq!(solve(r"vbgyor"), 30);
        assert_eq!(solve(r"vvvvvv"), 35);
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(input), 3544);
        b.iter(|| solve(input))
    }
}
