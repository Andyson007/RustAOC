#![feature(test)]

use std::cmp::Ordering;
extern crate test;

fn main() {
    let ans = solve("vnjqwtdb", 1683 + 100000000000000, 16);
    println!("{ans}")
}

const PRECOMPUTE: usize = 0;

pub fn solve(seed: &str, start: usize, length: usize) -> String {
    let start = start - 1;
    let mut password = seed.to_string();
    password.reserve_exact(PRECOMPUTE * (PRECOMPUTE + 1) * (PRECOMPUTE + 2).div_ceil(6));

    for i in 0..PRECOMPUTE {
        for c in password[i..2 * i + 1].to_string().chars().rev() {
            password.push(c);
        }
    }
    let entries = (PRECOMPUTE..)
        .scan(password.len(), |pos, x| {
            let ret = Entry {
                pos: *pos,
                copy_start: x,
                len: x + 1,
            };
            if ret.pos > start + length + x + 1 {
                return None;
            }
            *pos += x + 1;
            Some(ret)
        })
        .collect::<Vec<_>>();
    solve_internal(&password, &entries, start, start + length)
}

fn solve_internal(seed: &str, entries: &[Entry], mut start: usize, end: usize) -> String {
    eprintln!("[{start} {end}]");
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
    let entry_iter = entries
        .iter()
        .skip(get_idx(start - seed.len()))
        .skip_while(move |x| x.pos + x.len <= start);
    for entry in entry_iter {
        if start >= end {
            break;
        }
        let len = (end - start).min(entry.len - (start - entry.pos));
        eprintln!("{entry:?} {start} {end} {len}");
        let to_push = &solve_internal(
            seed,
            entries,
            entry.copy_start + entry.len - (start - entry.pos) - len,
            entry.copy_start + entry.len - (start - entry.pos),
        );
        ans.extend(to_push.chars().rev());
        start = entry.pos + entry.len;
    }
    ans
}

/// Gives an n such that x > n(n+1)(n+2)/6
/// Aims to be as large as possible
fn get_idx(x: usize) -> usize {
    let mut n = 1;
    while 6 * x > n * (n + 1) * (n + 2) {
        n *= 2;
    }
    let mut min = 1;
    let mut max = n;
    while min + 256 < max {
        let mid = (min + max) / 2 + 1;
        match (6 * x).cmp(&(mid * (mid + 1) * (mid + 2))) {
            Ordering::Less => max = mid - 1,
            Ordering::Equal => return mid,
            Ordering::Greater => min = mid,
        }
    }
    min - 1
}

fn entry(idx: usize) -> Entry {
    Entry {
        pos: idx * (idx + 1) * (idx + 2) / 6,
        copy_start: idx,
        len: idx + 1,
    }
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
