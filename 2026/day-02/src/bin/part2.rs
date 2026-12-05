fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    let mut counts = [0; 26];
    for x in input.lines().next().unwrap().bytes() {
        counts[(x - b'a') as usize] += 1;
    }
    let mut x = String::new();
    for y in "rvbgyo".bytes() {
        let c = counts[(y - b'a') as usize];
        for _ in 0..c {
            x.push(y as char);
        }
    }
    println!("{x}");
    println!("{counts:?}");
    calc_dist(&x)
}

pub fn calc_dist(input: &str) -> usize {
    let mut indices = [0; 26];
    indices[(b'r' - b'a') as usize] = 0;
    indices[(b'o' - b'a') as usize] = 1;
    indices[(b'y' - b'a') as usize] = 2;
    indices[(b'g' - b'a') as usize] = 3;
    indices[(b'b' - b'a') as usize] = 4;
    indices[(b'v' - b'a') as usize] = 5;
    let mut prev = 0;
    let mut dist = 0;
    for x in input.lines().next().unwrap().bytes() {
        let next = indices[(x - b'a') as usize];
        let diff = ((next + 5 - prev) % 6) + 1;
        dist += diff;
        prev = next;
        eprintln!("{dist}");
    }
    dist
}

#[cfg(test)]
mod test {
    use crate::solve;

    #[test]
    fn example() {
        assert_eq!(solve(r"rybryb"), 32);
        assert_eq!(solve(r"vrvbvg"), 33);
    }
}
