#![feature(test)]

use std::{hint::black_box, sync::atomic::compiler_fence};

extern crate test;

fn main() {
    for _ in 0..10000000 {
        let input = black_box("vnjqwtdb");
        let pos = black_box(1683 + 100000000000000);
        let len = black_box(16);
        let ans = solve(input, pos, len);
        black_box(ans);
        compiler_fence(std::sync::atomic::Ordering::SeqCst);
    }
}

pub fn solve(seed: &str, start: usize, length: usize) -> String {
    let start = start - 1;
    String::from_utf8(solve_internal(seed.as_bytes(), start, start + length)).unwrap()
}

fn solve_internal(seed: &[u8], mut start: usize, end: usize) -> Vec<u8> {
    if start == end {
        return Vec::new();
    }
    let mut ans = Vec::new();
    if start < seed.len() {
        if end <= seed.len() {
            return seed[start..end].to_vec();
        }
        ans.extend_from_slice(&seed[start..]);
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
        ans.extend(to_push.iter().rev());
        start = entry.pos + entry.len;
    }
    ans
}

fn get_idx(x: usize) -> usize {
    ((8 * x + 1).isqrt() - 1) / 2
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
