#![feature(test)]
extern crate test;

fn main() {
    let ans = solve("vnjqwtdb", 1683, 16);
    println!("{ans}")
}

pub fn solve(seed: &str, start: usize, length: usize) -> String {
    let start = start - 1 + 100000000000000;
    let seedlen = seed.len();
    let entries = (0..)
        .scan(seedlen, |pos, x| {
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
    solve_internal(seed, &entries, start, length)
}

fn solve_internal(seed: &str, entries: &[Entry], mut start: usize, mut length: usize) -> String {
    let original_length = length;
    if length == 0 {
        return String::new();
    }
    let mut ans = String::new();
    if start < seed.len() {
        if length <= seed.len() - start {
            return seed[start..][..length].to_string();
        }
        ans.push_str(&seed[start..]);
        length -= seed.len() - start;
        start = seed.len();
    }
    let entry_iter = entries.iter().skip_while(move |x| x.pos + x.len <= start);
    for entry in entry_iter {
        let to_push = &solve_internal(seed, entries, entry.copy_start, entry.len);
        ans.extend(to_push.chars().rev().skip(start - entry.pos).take(length));
        length = length.saturating_sub(entry.pos + entry.len - start);
        if length == 0 {
            break;
        }
        start = entry.pos + entry.len;
    }
    assert_eq!(length, 0);
    assert_eq!(ans.len(), original_length);
    ans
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
    fn p1() {
        let ans = solve("abcde", 60, 8);
        assert_eq!(ans, "dceacbed");
    }

    #[test]
    fn p2() {
        let ans = solve("abcde", 60 + 100000000000000, 8);
        assert_eq!(ans, "edebcaac");
    }

    #[bench]
    fn bench_2(b: &mut Bencher) {
        b.iter(|| solve("abcde", 60 + 100000000000000, 8));
    }
}
