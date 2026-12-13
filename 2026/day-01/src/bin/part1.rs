#![feature(test)]
extern crate test;

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    let mut counters = [0; 0x1000];
    let mut maxs = [0, 1, 2];
    for line in input.as_bytes().chunks(4) {
        let num = (u32::from_be_bytes(*line.as_array().unwrap()) >> 8) ^ 0x303030;
        let idx = (num & 0xff) | (num & 0xff0000) >> 8 | ((num & 0xff00) >> 4);

        counters[idx as usize] += 1;
        if !maxs.contains(&(idx as usize)) {
            let count = counters[idx as usize];
            if count > counters[maxs[0]] {
                maxs[0] = idx as usize;
            } else if count > counters[maxs[1]] {
                maxs[1] = idx as usize;
            } else if count > counters[maxs[2]] {
                maxs[2] = idx as usize;
            }
        }
    }
    maxs.map(|x| (x & 0x0f) + ((x & 0xf0) >> 4) * 10 + ((x & 0xf00) >> 8) * 100)
        .iter()
        .product()
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use test::Bencher;

    use crate::solve;

    #[bench]
    fn part1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(input), 99912526);
        b.iter(|| solve(input));
    }
}
