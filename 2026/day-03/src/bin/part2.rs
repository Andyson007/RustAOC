#![feature(test)]
extern crate test;

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    let mut cells = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let coords = input
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, x)| *x == '#')
                .map(|(j, c)| (i as isize, j as isize))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut count = 0;
    let width = cells.len() as isize;
    for i in 0..coords.len() - 1 {
        let a = coords[i];
        for j in i + 1..coords.len() {
            let b = coords[j];
            let c = (a.0 + (b.1 - a.1), a.1 - (b.0 - a.0));
            let d = (b.0 + c.0 - a.0, b.1 + c.1 - a.1);
            if c.0 < 0
                || c.0 >= width
                || d.0 < 0
                || d.0 >= width
                || c.1 < 0
                || c.1 >= width
                || d.1 < 0
                || d.1 >= width
            {
                continue;
            }
            if cells[c.0 as usize][c.1 as usize] && cells[d.0 as usize][d.1 as usize] {
                count += 1;
            }
        }
        cells[a.0 as usize][a.1 as usize] = false;
    }

    count
}

#[cfg(test)]
mod tests {
    use crate::solve;
    use test::Bencher;

    #[test]
    fn example() {
        let ans = solve(
            r"#######
#######
#######
#######
#######
#######
#######",
        );
        assert_eq!(ans, 196)
    }
    #[bench]
    fn part1(b: &mut Bencher) {
        let input = include_str!("../../input");
        assert_eq!(solve(input), 972);
        b.iter(|| solve(input));
    }
}
