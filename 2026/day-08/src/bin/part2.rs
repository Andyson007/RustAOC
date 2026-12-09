#![feature(test)]

use std::cmp::Ordering;
extern crate test;

fn main() {
    let ans = solve("vnjqwtdb", 1683 + 100000000000000, 16);
    println!("{ans}")
}

pub fn solve(seed: &str, start: usize, length: usize) -> String {
    let start = start - 1;
    solve_internal(seed, start, start + length)
}

fn solve_internal(seed: &str, mut start: usize, end: usize) -> String {
    if start == end {
        return String::new();
    }
    let mut ans = String::new();
    if start < seed.len() {
        if end <= seed.len() {
            return seed[start..end].to_string();
        }
        ans.push_str(&seed[start..]);
        start = seed.len();
    }
    let entry_iter = (get_idx(start - seed.len()))..;
    for i in entry_iter {
        let entry = Entry {
            pos: i * (i + 1) / 2 + seed.len(),
            copy_start: i,
            len: i + 1,
        };
        if start >= end {
            break;
        }
        let len = (end - start).min(entry.len - (start - entry.pos));
        let to_push = &solve_internal(
            seed,
            entry.copy_start + entry.len - (start - entry.pos) - len,
            entry.copy_start + entry.len - (start - entry.pos),
        );
        ans.extend(to_push.chars().rev());
        start = entry.pos + entry.len;
    }
    ans
}

/// Gives an n such that n(n+1)/2 < x
/// Aims to be as large as possible
fn get_idx(x: usize) -> usize {
    let mut n = 1;
    while 2 * x > n * (n + 1) {
        n *= 2;
    }
    let mut min = 0;
    let mut max = n;
    while min < max {
        let mid = (min + max) / 2 + 1;
        match (mid * (mid + 1)).cmp(&(2 * x)) {
            Ordering::Less => min = mid,
            Ordering::Equal => return mid,
            Ordering::Greater => max = mid - 1,
        }
    }
    min
}

#[derive(Debug)]
struct Entry {
    pos: usize,
    copy_start: usize,
    len: usize,
}

#[cfg(test)]
mod tests {
    use crate::solve;
    use test::bench::Bencher;

    #[test]
    fn example_p1() {
        let ans = solve("abcde", 60, 8);
        assert_eq!(ans, "dceacbed");
    }

    #[bench]
    fn p1_real_input(b: &mut Bencher) {
        b.iter(|| solve("vnjqwtdb", 1683, 16));
    }

    #[test]
    fn example_p2() {
        let ans = solve("abcde", 60 + 100000000000000, 8);
        assert_eq!(ans, "edebcaac");
    }

    #[test]
    fn p2_real_input() {
        let ans = solve("abcde", 60 + 100000000000000, 8);
        assert_eq!(ans, "edebcaac");
    }

    #[bench]
    fn bench_2(b: &mut Bencher) {
        b.iter(|| solve("vnjqwtdb", 1683 + 100000000000000, 16));
    }
}
