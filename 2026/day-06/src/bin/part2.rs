#![feature(test)]
#![feature(option_array_transpose)]
extern crate test;

use std::{
    collections::{HashMap, HashSet},
    mem,
};

fn main() {
    let ans = solve(include_str!("../../input"), LOOKUP, 2026);
    println!("{},{}", ans.0, ans.1)
}

pub fn gen_top(mut connections: HashMap<usize, Vec<usize>>) -> (Vec<usize>, Vec<usize>) {
    let mut border: Vec<usize> = vec![];
    for (src, dest) in &connections {
        if dest.len() == 2 {
            border.push(*src);
            break;
        }
    }
    let mut top = None;
    let mut curr = border[0];
    loop {
        let (idx, conn) = connections
            .get(&curr)
            .unwrap()
            .iter()
            .enumerate()
            .find(|(_, x)| connections.get(x).unwrap().len() < 4)
            .unwrap();
        let conn = *conn;
        border.push(conn);
        if connections.get(&conn).unwrap().len() == 2 {
            if top.is_none() {
                let last = *border.last().unwrap();
                top = Some(mem::replace(&mut border, vec![last]));
            } else {
                return (top.unwrap(), border);
            }
        }
        connections.get_mut(&curr).unwrap().remove(idx);
        let entry = connections.get_mut(&conn).unwrap();
        let idx = entry
            .iter()
            .enumerate()
            .find(|(_, x)| **x == curr)
            .unwrap()
            .0;
        entry.remove(idx);
        curr = conn;
    }
}

pub fn gen_grid(input: &str) -> Vec<Vec<usize>> {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.lines() {
        let (src_str, dests) = line.split_once('-').unwrap();
        let src = src_str.parse::<usize>().unwrap();
        for dest_str in dests.split(',') {
            let dest = dest_str.parse::<usize>().unwrap();
            connections.entry(src).or_default().push(dest);
            connections.entry(dest).or_default().push(src);
        }
    }

    let (top, _) = gen_top(connections.clone());
    let mut visited = top.iter().cloned().collect::<HashSet<_>>();
    let mut grid = vec![top];
    loop {
        let mut row = Vec::new();
        for node in grid.last().unwrap() {
            let Some(to_add) = connections
                .get(node)
                .unwrap()
                .iter()
                .find(|x| !visited.contains(x))
            else {
                return grid;
            };
            row.push(*to_add);
            visited.insert(*to_add);
        }
        grid.push(row);
    }
}

const LOOKUP: [(usize, (isize, isize)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

fn rotations<const N: usize>(
    locs: [(usize, usize); N],
    width: usize,
) -> impl Iterator<Item = [(usize, usize); N]> {
    // asume this just gets inlined anyways
    vec![
        locs,
        locs.map(|(y, x)| (x, width - y - 1)),
        locs.map(|(y, x)| (x, width - y - 1))
            .map(|(y, x)| (x, width - y - 1)),
        locs.map(|(y, x)| (x, width - y - 1))
            .map(|(y, x)| (x, width - y - 1))
            .map(|(y, x)| (x, width - y - 1)),
    ]
    .into_iter()
}

fn flips<const N: usize>(
    locs: [(usize, usize); N],
    width: usize,
) -> impl Iterator<Item = [(usize, usize); N]> {
    let flipped = locs.map(|(y, x)| (y, width - x - 1));
    rotations(locs, width).chain(rotations(flipped, width))
}

fn get_poi_locs<const N: usize>(grid: &[Vec<usize>], poi: [usize; N]) -> [(usize, usize); N] {
    let mut ret = [None; N];
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            let cell = grid[row][col];
            if let Some(idx) = poi.iter().position(|x| *x == cell) {
                ret[idx] = Some((row, col));
            }
        }
    }
    ret.transpose().unwrap()
}

fn solve(input: &str, lookup: [(usize, (isize, isize)); 3], sol: usize) -> (isize, isize) {
    let grid = gen_grid(input);
    let width = grid.len();
    let poi = [lookup[0].0, lookup[1].0, lookup[2].0, sol];
    let locs = get_poi_locs(&grid, poi);
    for locs in flips(locs, width) {
        let mut offsets = Vec::new();
        for (pos, look) in locs[0..3].iter().zip(lookup) {
            offsets.push((look.1.0 - pos.0 as isize, look.1.1 - pos.1 as isize));
        }
        if offsets.iter().all(|x| *x == offsets[0]) {
            let ans = (
                locs[3].0 as isize + offsets[0].0,
                locs[3].1 as isize + offsets[0].1,
            );
            return ans;
        }
    }
    panic!("Couldn't find solution")
}

#[cfg(test)]
mod tests {
    use test::{Bencher, black_box};

    use crate::{LOOKUP, gen_grid, solve};

    #[test]
    fn example() {
        let ans = solve(
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
            [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
            7,
        );
        assert_eq!(ans, (12, 22));
    }

    #[bench]
    fn part2(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        b.iter(|| solve(input, LOOKUP, 2026));
    }

    #[bench]
    fn gen_grid_(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        b.iter(|| gen_grid(input));
    }
}
