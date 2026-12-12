#![feature(test)]
extern crate test;

use std::{collections::HashMap, ops::Add};

fn main() {
    let ans = solve(parse(include_str!("../../input")));
    println!("{},{}", ans.0, ans.1)
}

fn parse<'a>(input: &'a str) -> HashMap<&'a str, Position<'a>> {
    input
        .lines()
        .map(|line| {
            let mut iter = line.split_whitespace();
            let a = iter.next().unwrap();
            iter.next(); // is
            (
                a,
                match iter.next().unwrap() {
                    "between" => {
                        let b = iter.next().unwrap();
                        iter.next().unwrap(); // and
                        let c = iter.next().unwrap();
                        Position::Between { a: b, b: c }
                    }
                    "at" => {
                        let coord = iter.next().unwrap();
                        let (x, y) = coord.split_once(',').unwrap();
                        Position::Absolute(Pos {
                            x: x.parse().unwrap(),
                            y: y.parse().unwrap(),
                        })
                    }
                    coord => {
                        let (x, y) = coord.split_once(',').unwrap();
                        iter.next(); // from
                        let b = iter.next().unwrap();
                        Position::Relative {
                            other: b,
                            vec: Pos {
                                x: x.parse().unwrap(),
                                y: y.parse().unwrap(),
                            },
                        }
                    }
                },
            )
        })
        .collect()
}

fn get_coord(name: &str, map: &HashMap<&str, Position<'_>>) -> Pos {
    match map.get(name).unwrap() {
        Position::Absolute(pos) => *pos,
        Position::Relative { other, vec } => get_coord(other, map) + *vec,
        Position::Between { a, b } => {
            let a_pos = get_coord(a, map);
            let b_pos = get_coord(b, map);
            Pos {
                x: (a_pos.x + b_pos.x) / 2,
                y: (a_pos.y + b_pos.y) / 2,
            }
        }
    }
}

fn solve<'a>(map: HashMap<&'a str, Position<'a>>) -> (isize, isize) {
    get_coord("SHOVEL", &map).as_tuple()
}

enum Position<'a> {
    Absolute(Pos),
    Relative { other: &'a str, vec: Pos },
    Between { a: &'a str, b: &'a str },
}

#[derive(Clone, Copy, Debug)]
struct Pos {
    pub x: isize,
    pub y: isize,
}

impl Pos {
    pub fn as_tuple(&self) -> (isize, isize) {
        (self.x, self.y)
    }
}

impl Add for Pos {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;
    use test::Bencher;

    use crate::{solve, parse};

    #[bench]
    fn part1(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(parse(input)), (14998, 12951));
        b.iter(|| solve(parse(input)));
    }
}
