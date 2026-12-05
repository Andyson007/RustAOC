use std::collections::HashMap;

fn main() {
    let ans = solve(parse(include_str!("../../input")));
    println!("{ans}")
}

fn parse(input: &str) -> impl Iterator<Item = usize> {
    input.lines().map(|x| x.parse().unwrap())
}

pub fn solve(iter: impl Iterator<Item = usize>) -> usize {
    let mut counts = HashMap::new();
    for line in iter {
        *counts.entry(line).or_insert(0) += 1;
    }
    let mut arr = counts.iter().collect::<Vec<_>>();
    arr.sort_by_key(|x| x.1);
    arr.reverse();
    println!("{arr:?}");

    arr[0].0 * arr[1].0 * arr[2].0
}
