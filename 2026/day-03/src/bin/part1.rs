#![feature(test)]
extern crate test;

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    let cells = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let coords = input
        .lines()
        .enumerate()
        .map(|(i, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, x)| *x == '#')
                .map(|(j, c)| j)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut count = 0;
    for (linenr, line) in coords.iter().enumerate() {
        for i in 0..line.len() - 1 {
            for j in i + 1..line.len() {
                let i = line[i];
                let j = line[j];
                if linenr + j - i >= cells.len() || linenr + j - i >= cells[linenr + j - i].len() {
                    break;
                }
                if cells[linenr + j - i][i] && cells[linenr + j - i][j] {
                    count += 1;
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use test::Bencher;

    use crate::solve;

    #[test]
    fn example() {
        let ans = solve(
            r"#..#
.##.
.##.
#..#",
        );
        assert_eq!(ans, 2)
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        let input = include_str!("../../input");
        assert_eq!(solve(input), 273);
        b.iter(|| solve(input));
    }
}
