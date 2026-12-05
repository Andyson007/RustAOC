use std::collections::HashSet;

fn main() {
    let ans = solve(include_str!("../../input"));
    println!("{ans}")
}

pub fn solve(input: &str) -> usize {
    let line = input.lines().collect::<String>();

    'outer: for i in 1..=line.len() {
        let mut iter = line.as_bytes().chunks_exact(i);
        let mut slice = line.as_bytes()[0..i].to_vec();
        for string in iter.by_ref().skip(1) {
            for j in 0..i {
                if string[j] == b'?' || slice[j] == string[j] {
                    continue;
                }
                if slice[j] == b'?' {
                    slice[j] = string[j];
                    continue;
                }
                continue 'outer;
            }
        }
        let string = iter.remainder();
        if !(0..iter.remainder().len())
            .all(|j| slice[j] == b'?' || string[j] == b'?' || slice[j] == string[j])
        {
            continue 'outer;
        }
        return i;
    }
    unreachable!()
}

#[cfg(test)]
mod test {
    use crate::solve;

    #[test]
    fn example() {
        let ans = solve(
            r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        );
        assert_eq!(ans, 16)
    }
}
