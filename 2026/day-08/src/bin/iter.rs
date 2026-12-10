#![feature(test)]
#![feature(iter_collect_into)]
#![cfg_attr(not(test), no_main)]

use day_08::stackvec::StackVec;
use std::{fmt::Debug, hint::black_box, ops};

extern crate test;

#[cfg_attr(not(test), unsafe(no_mangle))]
pub extern "C" fn main() {
    let input = black_box("vnjqwtdb");
    let pos = black_box(1683 + 100000000000000);
    let len = black_box(16);
    let ans = solve(input, pos, len);
    // println!("{ans:?}");
    assert_eq!(black_box(ans), "vbwtwnjvbdtqwnjv");
}

pub fn solve(seed: &str, start: usize, length: usize) -> String {
    let mut buf = String::with_capacity(length);

    GenString::new(&seed)
        .skip(start - 1)
        .take(length)
        .collect_into(unsafe { buf.as_mut_vec() });
    buf
}

#[derive(Debug)]
struct GenString<'a> {
    seed: &'a [u8],
    // the range represented * if its reversed or not
    stack: StackVec<8, (Range, bool)>,
}

impl Iterator for GenString<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        let (last, reved) = self.stack.last_mut()?;
        if !last.is_empty() {
            if *reved && last.end <= self.seed.len() {
                // revved can never be None end
                let ret = self.seed[last.end - 1];
                last.end -= 1;
                return Some(ret);
            } else if !*reved && last.start < self.seed.len() {
                let ret = self.seed[last.start];
                last.start += 1;
                return Some(ret);
            }
        }
        self.populate_stack(0);
        self.next()
    }

    fn nth(&mut self, n: usize) -> Option<u8>
    where
        Self: Sized,
    {
        // walk up the tree
        self.populate_stack(n);
        self.next()
    }
}

#[derive(Clone, Copy)]
struct Range {
    start: usize,
    end: usize,
}

impl Debug for Range {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}..{}", self.start, self.end))
    }
}

impl From<ops::Range<usize>> for Range {
    fn from(value: ops::Range<usize>) -> Self {
        Self {
            start: value.start,
            end: value.end,
        }
    }
}

impl From<ops::RangeFrom<usize>> for Range {
    fn from(value: ops::RangeFrom<usize>) -> Self {
        Self {
            start: value.start,
            end: usize::MAX,
        }
    }
}

impl Range {
    pub fn len(&self) -> Option<usize> {
        Some(self.end - self.start)
    }
    pub fn is_empty(&self) -> bool {
        self.start >= self.end
    }
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

impl<'a> GenString<'a> {
    pub fn new(seed: &'a impl AsRef<[u8]>) -> Self {
        let mut stack = StackVec::new();
        stack.push(((0..).into(), false));
        Self {
            seed: seed.as_ref(),
            stack,
        }
    }

    pub fn populate_stack(&mut self, mut skip: usize) {
        while let Some((mut last, revved)) = self.stack.pop() {
            if last.is_empty() {
                continue;
            }
            if !revved {
                match last.len() {
                    Some(x) if x <= skip => {
                        skip -= x;
                        continue;
                    }
                    _ => {
                        last.start += skip;
                        skip = 0;
                    }
                }
                if last.start < self.seed.len() {
                    self.stack.push((last, revved));
                    return;
                }
                let i = get_idx(last.start - self.seed.len());

                let entry = Entry {
                    pos: i * (i + 1) / 2 + self.seed.len(),
                    copy_start: i,
                    len: i + 1,
                };
                let new_start = entry.pos + entry.len;
                if new_start < last.end {
                    self.stack.push((Range::new(new_start, last.end), revved));
                }
                let entry_max = entry.len - (last.start - entry.pos);
                let len = (last.end - last.start).min(entry_max);
                self.stack.push((
                    (entry.copy_start + entry.len - (last.start - entry.pos) - len
                        ..entry.copy_start + entry.len - (last.start - entry.pos))
                        .into(),
                    !revved,
                ));
            } else if revved {
                let mut end = last.end;
                match last.len() {
                    Some(x) => {
                        if x <= skip {
                            skip -= x;
                            continue;
                        } else {
                            end -= skip;
                            skip = 0;
                        }
                    }
                    None => unreachable!(),
                }
                if last.end <= self.seed.len() {
                    self.stack.push((last, revved));
                    return;
                }
                let i = get_idx(end - self.seed.len() - 1);

                let entry = Entry {
                    pos: i * (i + 1) / 2 + self.seed.len(),
                    copy_start: i,
                    len: i + 1,
                };
                if last.start < entry.pos {
                    self.stack.push((Range::new(last.start, entry.pos), revved))
                }
                let entry_start = last.start.max(entry.pos);
                let entry_max = entry.len - (entry_start - entry.pos);
                let len = (last.end - entry_start).min(entry_max);
                self.stack.push((
                    (entry.copy_start + entry.len - (entry_start - entry.pos) - len
                        ..entry.copy_start + entry.len - (entry_start - entry.pos))
                        .into(),
                    !revved,
                ));
            }
        }
    }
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
        assert_eq!(solve("vnjqwtdb", 1683, 16), "qvbdtwnjwqjdtwqv");
        b.iter(|| solve("vnjqwtdb", 1683, 16));
    }

    #[test]
    fn example_p2() {
        let ans = solve("abcde", 60 + 100000000000000, 8);
        assert_eq!(ans, "edebcaac");
    }

    #[bench]
    fn bench_2(b: &mut Bencher) {
        let ans = solve("vnjqwtdb", 1683 + 100000000000000, 16);
        assert_eq!(ans, "vbwtwnjvbdtqwnjv");
        b.iter(|| solve("vnjqwtdb", 1683 + 100000000000000, 16));
    }
}
