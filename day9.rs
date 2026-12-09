use std::collections::BTreeMap;
use std::collections::VecDeque;
use std::fs::read_to_string;

type Coord = (i64, i64);
#[derive(Clone, Debug)]
struct Grid {
    width: i64,
    height: i64,
    cells: BTreeMap<Coord, char>,
    colors: BTreeMap<Coord, i64>,
}
#[derive(Copy, Clone, Debug, PartialEq)]
enum Connection {
    Blocked,
    Allowed,
    Required,
}
use Connection::*;
type Mask = [Connection; 4];

fn main() {
    let sample = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    let sample_part1 = part1(&Grid::parse(&sample));
    println!("sample part1: {:?}", sample_part1);
    assert_eq!(sample_part1, 1853455);
    let sample_part2 = part2(&Grid::parse(&sample));
    println!("sample part2: {:?}", sample_part2);
    assert_eq!(sample_part2, 2663193);

    let input = read_to_string("day9.txt").unwrap();

    println!("part1={:?}", part1(&Grid::parse(&input)));
    println!("part2={:?}", part2(&Grid::parse(&input)));
}

fn outgoing_mask(c: char) -> Mask {
    match c {
        '.' => [Allowed, Allowed, Allowed, Allowed],
        'F' => [Required, Required, Blocked, Blocked],
        'L' => [Required, Blocked, Blocked, Required],
        '7' => [Blocked, Required, Required, Blocked],
        'J' => [Blocked, Blocked, Required, Required],
        '|' => [Blocked, Required, Blocked, Required],
        '-' => [Required, Blocked, Required, Blocked],
        _ => panic!(),
    }
}

fn trace_cost(c: char) -> i64 {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

impl Grid {
    fn parse(input: &str) -> Self {
        let cells: BTreeMap<Coord, char> = input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .filter(|&(_, c)| c != '#')
                    .map(move |(x, c)| ((x as i64, y as i64), c))
            })
            .collect();
        let mut width: i64 = 0;
        let mut height: i64 = 0;
        for ((x, y), _) in cells.iter() {
            height = height.max(*y + 1);
            width = width.max(*x + 1);
        }
        Grid {
            width: width,
            height: height,
            cells: cells,
            colors: BTreeMap::<Coord, i64>::new(),
        }
    }

    fn neighbor_mask(self: &Grid, (x, y): Coord) -> Mask {
        let color = self.colors.get(&(x, y));
        let neighbors = [(x + 1, y), (x, y + 1), (x - 1, y), (x, y - 1)];
        let mut result: Mask = [Blocked; 4];
        for dir in 0..4 {
            let neighbor = neighbors[dir];
            let neighbor_c = self.cells.get(&neighbor);
            result[dir] = match (color, self.colors.get(&neighbor), neighbor_c) {
                (Some(col1), Some(col2), Some('.')) if col1 == col2 => Blocked,
                (_, _, None) => Blocked,
                (_, _, Some(&c)) => outgoing_mask(c)[(dir + 2) % 4],
            }
        }
        result
    }

    fn show(self: &Grid) {
        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(&color) = self.colors.get(&(x, y)) {
                    print!("\x1b[38;5;{color}m");
                }
                print!(
                    "{}",
                    match self.cells.get(&(x, y)) {
                        Some('|') => '│',
                        Some('-') => '─',
                        Some('F') => '┌',
                        Some('7') => '┐',
                        Some('L') => '└',
                        Some('J') => '┘',
                        Some('.') => '⋅',
                        None => ' ',
                        _ => panic!(),
                    }
                );
            }
            println!("");
        }
        print!("\x1b[0m");
    }

    fn fill_step(self: &mut Grid) -> bool {
        let mut cell_updates = BTreeMap::<Coord, char>::new();
        for (&pos, _) in self.cells.iter().filter(|&(_, &c)| c == '.') {
            let mask = self.neighbor_mask(pos);
            if let Some(new_c) = match mask {
                [_, _, Blocked, Blocked] | [Required, Required, _, _] => Some('F'),
                [_, Blocked, Blocked, _] | [Required, _, _, Required] => Some('L'),
                [Blocked, _, _, Blocked] | [_, Required, Required, _] => Some('7'),
                [Blocked, Blocked, _, _] | [_, _, Required, Required] => Some('J'),
                [Required, _, Required, _] | [_, Blocked, _, Blocked] => Some('-'),
                [Blocked, _, Blocked, _] | [_, Required, _, Required] => Some('|'),
                _ => None,
            } {
                cell_updates.insert(pos, new_c);
            }
        }
        if !cell_updates.is_empty() {
            self.cells.append(&mut cell_updates);
            true
        } else {
            false
        }
    }

    fn autofill(self: &mut Grid) {
        while self.fill_step() {}
    }

    fn cost(self: &Grid) -> i64 {
        let mut result = 0;
        for ((x, y), &c) in self.cells.iter() {
            let factor = 1000 * x + y + 1;

            result += trace_cost(c) * factor;
        }
        result
    }

    fn colorize(&mut self) -> i64 {
        self.colors.clear();
        let mut color: i64 = 0;
        for (&p, &c) in self.cells.iter() {
            if c == '.' || self.colors.contains_key(&p) {
                continue;
            }
            let mut edge = VecDeque::<Coord>::from([p]);
            while let Some(pos) = edge.pop_front() {
                let Some(&c) = self.cells.get(&pos) else {
                    continue;
                };
                self.colors.insert(pos, color);
                let mask = outgoing_mask(c);
                for dir in 0..4 {
                    if mask[dir] == Required {
                        let (x, y) = pos;
                        let new_pos = match dir {
                            0 => (x + 1, y),
                            1 => (x, y + 1),
                            2 => (x - 1, y),
                            3 => (x, y - 1),
                            _ => panic!(),
                        };
                        if !self.colors.contains_key(&new_pos) {
                            edge.push_back(new_pos);
                        }
                    }
                }
            }
            color += 1;
        }
        println!("used {color} colors");
        color
    }
}

fn part1(grid: &Grid) -> i64 {
    let mut grid = grid.clone();
    grid.autofill();
    grid.cost()
}

fn part2(grid: &Grid) -> i64 {
    let mut grid = grid.clone();
    grid.autofill();
    while grid.colorize() > 1 {
        grid.show();
        grid.autofill();
    }
    grid.show();
    grid.cost()
}
