#![feature(test)]
extern crate test;

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    let mut counters = [0; 0x1000];
    let mut mins = [0, 0, 0];
    let mut mincounter = 0;
    for line in input.as_bytes().chunks(4) {
        let num = (u32::from_be_bytes(*line.as_array().unwrap()) >> 8) ^ 0x303030;
        let idx = (num & 0xff) | (num & 0xff0000) >> 8 | ((num & 0xff00) >> 4);

        counters[idx as usize] += 1;
        if mincounter < 3 {
            mins[mincounter] = idx as usize;
            mincounter += 1;
        }
    }
    for (idx, count) in counters.into_iter().enumerate() {
        if count == 0 {
            continue;
        }
        if count < counters[mins[0]] {
            mins[0] = idx as usize;
        } else if count < counters[mins[1]] {
            mins[1] = idx as usize;
        } else if count < counters[mins[2]] {
            mins[2] = idx as usize;
        }
    }
    mins.map(|x| (x & 0x0f) + ((x & 0xf0) >> 4) * 10 + ((x & 0xf00) >> 8) * 100)
        .iter()
        .product()
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use test::Bencher;

    use crate::solve;

    #[bench]
    fn part2(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(input), 544753692);
        b.iter(|| solve(input));
    }
}
