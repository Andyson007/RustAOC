#![feature(test)]
extern crate test;

use std::{
    collections::{HashMap, HashSet},
    mem,
};

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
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

pub fn solve(input: &str) -> usize {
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

    let (top, side) = gen_top(connections.clone());
    let width = top.len();
    let height = side.len();
    let mut visited = top.iter().cloned().collect::<HashSet<_>>();
    let mut grid = vec![top];
    for _ in 0..(height - 1) / 2 {
        let mut row = Vec::new();
        for node in grid.last().unwrap() {
            let Some(to_add) = connections
                .get(node)
                .unwrap()
                .iter()
                .find(|x| !visited.contains(x))
            else {
                panic!("Too few rows");
            };
            row.push(*to_add);
            visited.insert(*to_add);
        }
        grid.push(row);
    }

   grid.last().unwrap()[(width - 1) / 2]
}

#[cfg(test)]
mod tests {
    use crate::solve;
    use test::{Bencher, black_box};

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
        );
        assert_eq!(ans, 6);
    }

    #[bench]
    fn part1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        b.iter(|| solve(input));
    }
}
