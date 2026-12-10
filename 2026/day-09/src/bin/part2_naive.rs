#![feature(test)]
extern crate test;
use std::fmt::Display;

fn main() {
    let ans = solve(parse(include_str!("../../input")));
    println!("{ans}");
}

fn parse(input: &str) -> Vec<Vec<Cell>> {
    input
        .lines()
        .map(|line| line.chars().map(Cell::from_char).collect())
        .collect()
}

fn solve(mut grid: Vec<Vec<Cell>>) -> usize {
    forced_reduction(&mut grid);
    while grid
        .iter()
        .any(|x| x.iter().any(|x| matches!(x, Cell::Damaged)))
    {
        display(&grid);
        grid = deduced_reduction(grid);
    }
    calculate(&grid)
}

fn calculate(grid: &[Vec<Cell>]) -> usize {
    let mut sum = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            sum += grid[y][x].get_value() * (1 + y + 1000 * x);
        }
    }
    sum
}

fn deduced_reduction(grid: Vec<Vec<Cell>>) -> Vec<Vec<Cell>> {
    let height = grid.len();
    let width = grid[0].len();
    for y in 0..height {
        for x in 0..width {
            if grid[y][x] != Cell::Damaged {
                continue;
            }
            let mut possibles = vec![];
            for guess in &Cell::SHAPES {
                let mut grid = grid.clone();
                grid[y][x] = *guess;

                forced_reduction(&mut grid);
                possibles.push((!has_contradiction(&grid), grid));
            }
            if y == 4 && x == 1 {
                // panic!("{:?}", possibles.iter().map(|x| x.0).collect::<Vec<_>>());
            }
            if possibles.iter().filter(|x| x.0).count() == 1 {
                return possibles.into_iter().find(|x| x.0).unwrap().1;
            }
        }
    }
    for y in 0..height {
        for x in 0..width {
            if grid[y][x] != Cell::Damaged {
                continue;
            }
            let mut possibles = vec![];
            for guess in &Cell::SHAPES {
                let mut grid = grid.clone();
                grid[y][x] = *guess;

                forced_reduction(&mut grid);
                display(&grid);
                possibles.push((!has_contradiction(&grid), grid));
            }
            panic!("{:?}", possibles.iter().map(|x| x.0).collect::<Vec<_>>());
        }
    }
    panic!("stuck");
}

fn has_contradiction(grid: &[Vec<Cell>]) -> bool {
    let blockades = grid
        .iter()
        .map(|x| x.iter().filter(|x| matches!(x, Cell::Obstruction)).count())
        .sum::<usize>();
    if !valid_connections(grid) {
        return true;
    }
    let height = grid.len();
    let width = grid[0].len();
    let mut considered = vec![vec![false; width]; height];
    for y in 0..height {
        for x in 0..width {
            if considered[y][x] || grid[y][x] == Cell::Damaged {
                continue;
            }
            considered[y][x] = true;
            let (x, y) = (x as isize, y as isize);
            let [a, b] = match grid[y as usize][x as usize] {
                Cell::Obstruction => continue,
                Cell::Damaged => continue,
                Cell::Horizontal => [(x - 1, y), (x + 1, y)],
                Cell::Vertical => [(x, y + 1), (x, y - 1)],
                Cell::BR => [(x, y + 1), (x + 1, y)],
                Cell::TL => [(x, y - 1), (x - 1, y)],
                Cell::TR => [(x, y - 1), (x + 1, y)],
                Cell::BL => [(x, y + 1), (x - 1, y)],
            };

            if b.0 < 0 || b.0 >= height as isize || b.1 < 0 || b.1 >= width as isize {
                return true;
            }
            considered[b.1 as usize][b.0 as usize] = true;
            let mut todo = vec![(b.0, b.1)];
            let mut len = 2;
            while let Some((x, y)) = todo.pop() {
                len += 1;
                let consider = match grid[y as usize][x as usize] {
                    Cell::Obstruction => return true,
                    Cell::Damaged => continue,
                    Cell::Horizontal => [(x - 1, y), (x + 1, y)],
                    Cell::Vertical => [(x, y + 1), (x, y - 1)],
                    Cell::BR => [(x, y + 1), (x + 1, y)],
                    Cell::TL => [(x, y - 1), (x - 1, y)],
                    Cell::TR => [(x, y - 1), (x + 1, y)],
                    Cell::BL => [(x, y + 1), (x - 1, y)],
                };
                for (new_x, new_y) in consider {
                    if new_x < 0 || new_x >= width as isize || new_y < 0 || new_y >= height as isize
                    {
                        return true;
                    }
                    if (new_x, new_y) == (a.0, a.1) {
                        // we've found a loop. its a contradiction unless the loop loops around
                        // everything
                        return len != width * height - blockades;
                    }
                    if !considered[new_y as usize][new_x as usize] {
                        todo.push((new_x, new_y));
                        considered[new_y as usize][new_x as usize] = true;
                    }
                }
            }
            let mut todo = vec![(a.0, a.1)];
            while let Some((x, y)) = todo.pop() {
                let consider = match grid[y as usize][x as usize] {
                    Cell::Obstruction => return true,
                    Cell::Damaged => continue,
                    Cell::Horizontal => [(x - 1, y), (x + 1, y)],
                    Cell::Vertical => [(x, y + 1), (x, y - 1)],
                    Cell::BR => [(x, y + 1), (x + 1, y)],
                    Cell::TL => [(x, y - 1), (x - 1, y)],
                    Cell::TR => [(x, y - 1), (x + 1, y)],
                    Cell::BL => [(x, y + 1), (x - 1, y)],
                };
                for (new_x, new_y) in consider {
                    if new_x < 0 || new_x >= width as isize || new_y < 0 || new_y >= height as isize
                    {
                        return true;
                    }
                    if !considered[new_y as usize][new_x as usize] {
                        todo.push((new_x, new_y));
                        considered[new_y as usize][new_x as usize] = true;
                    }
                }
            }
        }
    }

    false
}

fn valid_connections(grid: &[Vec<Cell>]) -> bool {
    let height = grid.len();
    let width = grid[0].len();
    for y in 0..height {
        for x in 0..width - 1 {
            match grid[y][x] {
                Cell::Obstruction => (),
                Cell::Damaged => (),
                Cell::BR | Cell::TR | Cell::Horizontal => {
                    if !grid[y][x + 1].has_connection(Dir::Left).unwrap_or(true) {
                        return false;
                    }
                }
                Cell::Vertical => (),
                Cell::TL => (),
                Cell::BL => (),
            }
        }
    }
    for y in 0..height {
        for x in 1..width {
            match grid[y][x] {
                Cell::Obstruction => (),
                Cell::Damaged => (),
                Cell::BL | Cell::TL | Cell::Horizontal => {
                    if !grid[y][x - 1].has_connection(Dir::Right).unwrap_or(true) {
                        return false;
                    }
                }
                Cell::Vertical => (),
                Cell::TR => (),
                Cell::BR => (),
            }
        }
    }
    for y in 0..height - 1 {
        for x in 0..width {
            match grid[y][x] {
                Cell::Obstruction => (),
                Cell::Damaged => (),
                Cell::BR | Cell::BL | Cell::Vertical => {
                    if !grid[y + 1][x].has_connection(Dir::Up).unwrap_or(true) {
                        return false;
                    }
                }
                Cell::Horizontal => (),
                Cell::TL => (),
                Cell::TR => (),
            }
        }
    }
    for y in 1..height {
        for x in 0..width {
            match grid[y][x] {
                Cell::Obstruction => (),
                Cell::Damaged => (),
                Cell::TL | Cell::TR | Cell::Vertical => {
                    if !grid[y - 1][x].has_connection(Dir::Down).unwrap_or(true) {
                        return false;
                    }
                }
                Cell::Horizontal => (),
                Cell::BR => (),
                Cell::BL => (),
            }
        }
    }
    true
}

fn forced_reduction(grid: &mut [Vec<Cell>]) {
    let mut progress = true;
    let height = grid.len();
    let width = grid[0].len();
    while progress {
        progress = false;
        for y in 0..height {
            for x in 0..width {
                if grid[y][x] != Cell::Damaged {
                    continue;
                }
                let left = match (x != 0).then(|| &grid[y][x - 1]) {
                    None => (false, false),
                    Some(a) => match a.has_connection(Dir::Right) {
                        Some(b) => (b, true),
                        None => (true, false),
                    },
                };
                let right = match grid[y].get(x + 1) {
                    None => (false, false),
                    Some(a) => match a.has_connection(Dir::Left) {
                        Some(b) => (b, true),
                        None => (true, false),
                    },
                };
                let up = match (y != 0).then(|| &grid[y - 1][x]) {
                    None => (false, false),
                    Some(a) => match a.has_connection(Dir::Down) {
                        Some(b) => (b, true),
                        None => (true, false),
                    },
                };
                let down = match grid.get(y + 1) {
                    None => (false, false),
                    Some(row) => match row[x].has_connection(Dir::Up) {
                        Some(b) => (b, true),
                        None => (true, false),
                    },
                };

                let Some(cell) = Cell::from_dirs(left.0, right.0, up.0, down.0).or_else(|| {
                    Cell::from_dirs(
                        left.0 && left.1,
                        right.0 && right.1,
                        up.0 && up.1,
                        down.0 && down.1,
                    )
                }) else {
                    continue;
                };
                grid[y][x] = cell;
                progress = true;
            }
        }
    }
}

fn display(grid: &[Vec<Cell>]) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            // print!("{}", grid[y][x]);
        }
        // println!();
    }
    // println!();
}

enum Dir {
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Cell {
    Obstruction,
    Damaged,
    Horizontal,
    Vertical,
    BR,
    TL,
    TR,
    BL,
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Cell::Obstruction => '#',
                Cell::Damaged => '.',
                Cell::Horizontal => '─',
                Cell::Vertical => '│',
                Cell::BR => '┌',
                Cell::TL => '┘',
                Cell::TR => '└',
                Cell::BL => '┐',
            }
        )
    }
}

impl Cell {
    const SHAPES: [Cell; 6] = [
        Self::Horizontal,
        Self::Vertical,
        Self::BR,
        Self::TL,
        Self::TR,
        Self::BL,
    ];

    pub fn from_dirs(left: bool, right: bool, up: bool, down: bool) -> Option<Self> {
        match (left, right, up, down) {
            (true, true, false, false) => Some(Self::Horizontal),
            (true, false, true, false) => Some(Self::TL),
            (true, false, false, true) => Some(Self::BL),
            (false, true, true, false) => Some(Self::TR),
            (false, true, false, true) => Some(Self::BR),
            (false, false, true, true) => Some(Self::Vertical),
            (true, true, true, false)
            | (true, true, false, true)
            | (false, true, false, false)
            | (true, false, true, true)
            | (true, false, false, false)
            | (false, true, true, true)
            | (false, false, true, false)
            | (false, false, false, true)
            | (false, false, false, false)
            | (true, true, true, true) => None,
        }
    }

    pub fn has_connection(&self, dir: Dir) -> Option<bool> {
        match self {
            Cell::Obstruction => Some(false),
            Cell::Damaged => None,
            Cell::Horizontal => Some(matches!(dir, Dir::Left | Dir::Right)),
            Cell::Vertical => Some(matches!(dir, Dir::Up | Dir::Down)),
            Cell::BR => Some(matches!(dir, Dir::Down | Dir::Right)),
            Cell::TL => Some(matches!(dir, Dir::Up | Dir::Left)),
            Cell::TR => Some(matches!(dir, Dir::Up | Dir::Right)),
            Cell::BL => Some(matches!(dir, Dir::Down | Dir::Left)),
        }
    }
    pub fn from_char(c: char) -> Self {
        match c {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' | '│' => Self::Vertical,
            '-' | '─' => Self::Horizontal,
            'F' | '┌' => Self::BR,
            '7' | '┐' => Self::BL,
            'L' | '└' => Self::TR,
            'J' | '┘' => Self::TL,
            x => panic!("Could not recognize: {x}"),
        }
    }

    pub fn get_value(&self) -> usize {
        match self {
            Cell::Obstruction => 0,
            Cell::Damaged => 0,
            Cell::Horizontal => 3,
            Cell::Vertical => 2,
            Cell::BR => 5,
            Cell::BL => 7,
            Cell::TR => 11,
            Cell::TL => 13,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

use crate::{
        Cell, deduced_reduction, display, forced_reduction, has_contradiction, parse, solve,
        valid_connections,
    };

    use test::Bencher;

    #[bench]
    fn part2_bench(b: &mut Bencher) {
        let input = black_box(include_str!("../../input"));
        assert_eq!(solve(parse(input)), 8696103807);
        b.iter(|| solve(parse(input)));
    }

    #[test]
    fn simple_deduced() {
        let ans = deduced_reduction(parse(
            "F..7
L..J",
        ));
        assert_eq!(ans[0][0], Cell::BR);
        assert_eq!(ans[0][1], Cell::Horizontal);
        assert_eq!(ans[0][2], Cell::Horizontal);
        assert_eq!(ans[0][3], Cell::BL);
        assert_eq!(ans[1][0], Cell::TR);
        assert_eq!(ans[1][1], Cell::Horizontal);
        assert_eq!(ans[1][2], Cell::Horizontal);
        assert_eq!(ans[1][3], Cell::TL);
    }

    #[test]
    fn example_error() {
        assert_eq!(
            has_contradiction(&parse(
                "┌┐┌───┐┌─┐
│││┌─┐│└..
..││┌┘└─..
...└┘┌─..┘
└..┐#└..─┐
┌..┘┌─.┌┐│
│┌┐#└..│││
│││┌...┘└┘
││││..───┐
└┘└┘└────┘",
            )),
            true
        );
    }

    #[test]
    fn example_error2() {
        let mut grid = parse(
            "┌┐┌─.....┐
│││┌-.│└..
..││┌┘└─..
...└┘┌─..┘
└..┐#└..─┐
┌..┘┌─.┌┐│
│┌┐#└..│││
│││┌...┘└┘
││││..───┐
└┘└┘└────┘",
        );
        forced_reduction(&mut grid);
        display(&grid);
        assert_eq!(has_contradiction(&grid), true);
    }

    #[test]
    fn example_error3() {
        let mut grid = parse(
            "┌┐┌─.....┐
│││┌J.│└..
..││┌┘└─..
...└┘┌─..┘
└..┐#└..─┐
┌..┘┌─.┌┐│
│┌┐#└..│││
│││┌...┘└┘
││││..───┐
└┘└┘└────┘",
        );
        forced_reduction(&mut grid);
        display(&grid);
        assert_eq!(has_contradiction(&grid), false);
    }

    #[test]
    fn example_error4() {
        let mut grid = parse(
            "┌┐┌─┐┌┐┌─┐
│││┌┘││└┐│
J.││┌┘└─┘│
...└┘┌───┘
└..┐#└───┐
┌..┘┌─┐┌┐│
│┌┐#└..│││
│││┌...┘└┘
││││..───┐
└┘└┘└────┘",
        );
        forced_reduction(&mut grid);
        display(&grid);
        assert_eq!(has_contradiction(&grid), true);
    }

    #[test]
    fn example_error5() {
        let mut grid = parse(
            "┌┐┌─┐┌┐┌─┐
│││┌┘││└┐│
..││┌┘└─┘│
...└┘┌───┘
└F.┐#└───┐
┌..┘┌─┐┌┐│
│┌┐#└..│││
│││┌...┘└┘
││││..───┐
└┘└┘└────┘",
        );
        forced_reduction(&mut grid);
        display(&grid);
        assert_eq!(has_contradiction(&grid), true);
    }

    #[test]
    fn example_error6() {
        let mut grid = parse(
            "┌┐┌─┐┌┐┌─┐
│││┌┘││└┐│
││││┌┘└─┘│
│└┘└┘┌───┘
└──┐#└───┐
┌──┘┌─┐┌┐│
│┌┐#└┐││││
│││┌┐│└┘└┘
│││││└───┐
└┘└┘└────┘",
        );
        forced_reduction(&mut grid);
        display(&grid);
        assert_eq!(has_contradiction(&grid), false);
    }

    #[test]
    fn valid_connections_t() {
        assert_eq!(valid_connections(&parse("FL")), false);
        assert_eq!(valid_connections(&parse("FJ")), true);
        assert_eq!(
            valid_connections(&parse(
                "F
J"
            )),
            true
        );
        assert_eq!(
            valid_connections(&parse(
                "F
F"
            )),
            false
        );
        assert_eq!(
            valid_connections(&parse(
                "F--7
L--J"
            )),
            true
        );
    }

    #[test]
    fn simple_contradiction() {
        assert_eq!(
            has_contradiction(&parse(
                "F7F7
LJLJ",
            )),
            true
        );
        assert_eq!(
            has_contradiction(&parse(
                "F--7
L--J",
            )),
            false
        );
    }

    #[test]
    fn example() {
        let ans = solve(parse(
            "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        ));
        assert_eq!(ans, 2663193)
    }
}
