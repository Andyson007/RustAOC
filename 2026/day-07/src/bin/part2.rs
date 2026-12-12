#![feature(test)]
#![feature(trait_alias)]
extern crate test;
use std::fmt::Debug;
use std::{
    collections::{HashMap, hash_map::Entry},
    ops::{Add, Div},
};

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{},{}", ans.0, ans.1);
}

fn solve(input: &str) -> (isize, isize) {
    let mut x_matrix: Vec<Vec<isize>> = Vec::new();
    let mut y_matrix: Vec<Vec<isize>> = Vec::new();
    let mut indexlookup = HashMap::new();
    let mut nextindex = 0;
    for line in input.lines() {
        let mut iter = line.split_whitespace();
        let a_name = iter.next().unwrap();
        let a = match indexlookup.entry(a_name) {
            Entry::Occupied(occupied_entry) => *occupied_entry.get(),
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(nextindex);
                nextindex += 1;
                nextindex - 1
            }
        };
        iter.next(); // is

        match iter.next().unwrap() {
            "between" => {
                let b_name = iter.next().unwrap();
                let b = match indexlookup.entry(b_name) {
                    Entry::Occupied(occupied_entry) => *occupied_entry.get(),
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(nextindex);
                        nextindex += 1;
                        nextindex - 1
                    }
                };
                iter.next().unwrap(); // and
                let c_name = iter.next().unwrap();
                let c = match indexlookup.entry(c_name) {
                    Entry::Occupied(occupied_entry) => *occupied_entry.get(),
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(nextindex);
                        nextindex += 1;
                        nextindex - 1
                    }
                };
                constraints_x.push(Constraint::Between { a, b, c });
                constraints_y.push(Constraint::Between { a, b, c });
            }
            "at" => {
                let coord = iter.next().unwrap();
                let (x, y) = coord.split_once(',').unwrap();
                constraints_x.push(Constraint::Exact {
                    a,
                    v: x.parse().unwrap(),
                });
                constraints_y.push(Constraint::Exact {
                    a,
                    v: y.parse().unwrap(),
                });
            }
            coord => {
                let (x, y) = coord.split_once(',').unwrap();
                iter.next(); // from
                let b_name = iter.next().unwrap();
                let b = match indexlookup.entry(b_name) {
                    Entry::Occupied(occupied_entry) => *occupied_entry.get(),
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(nextindex);
                        nextindex += 1;
                        nextindex - 1
                    }
                };
                constraints_x.push(Constraint::Offset {
                    a,
                    b,
                    v: x.parse().unwrap(),
                });
                constraints_y.push(Constraint::Offset {
                    a,
                    b,
                    v: y.parse().unwrap(),
                });
            }
        }
    }
    todo!()
}
