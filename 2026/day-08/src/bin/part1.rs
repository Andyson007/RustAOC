#![feature(test)]
extern crate test;

fn main() {
    let ans = solve("vnjqwtdb", 1683, 16);
    println!("{ans}")
}

pub fn solve(seed: &str, start: usize, length: usize) -> String {
    let mut i = 0;
    let mut password = seed.to_string();
    while password.len() < start + length {
        for c in password[i..2 * i + 1].to_string().chars().rev() {
            password.push(c);
        }
        i += 1;
    }
    println!("{password:?}");
    password[start - 1..][..length].to_string()
}

#[cfg(test)]
mod tests {
    use crate::solve;
    use test::Bencher;
    #[test]
    fn example() {
        let ans = solve("abcde", 60, 8);
        assert_eq!(ans, "dceacbed");
    }

    #[ignore]
    #[bench]
    fn p1_real_input(b: &mut Bencher) {
        b.iter(|| solve("vnjqwtdb", 1683, 16));
    }
}
