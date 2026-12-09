use std::collections::BTreeMap;
use std::fs::read_to_string;

type Coord = (i64, i64);
#[derive(Debug, Clone)]
struct Grid {
    width: i64,
    height: i64,
    cells: BTreeMap<Coord, char>,
}
#[derive(Copy, Clone, Debug)]
enum Connection {
    Blocked,
    Open,
    Required,
}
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
    let sample_part1 = part1(&mut parse(&sample));
    println!("sample part1: {:?}", sample_part1);
    assert!(sample_part1 == 1853455);
    let sample_part2 = part2(&mut parse(&sample));
    println!("sample part2: {:?}", sample_part2);
    // assert!(sample_part2 == 2663193);
    //
    let input = read_to_string("day9.txt").unwrap();

    // println!("part1={:?}", part1(&mut parse(&input)));
    println!("part2={:?}", part2(&mut parse(&input)));
}

fn parse(input: &str) -> Grid {
    let mut width: i64 = 0;
    let mut height: i64 = 0;
    let cells: BTreeMap<(i64, i64), char> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| ((x as i64, y as i64), c))
        })
        .collect();
    for ((x, y), _) in cells.iter() {
        height = height.max(*y + 1);
        width = width.max(*x + 1);
    }
    Grid {
        width: width,
        height: height,
        cells: cells,
    }
}

fn outgoing_mask(c: char) -> Mask {
    match c {
        '#' => [
            Connection::Blocked,
            Connection::Blocked,
            Connection::Blocked,
            Connection::Blocked,
        ],
        '.' => [
            Connection::Open,
            Connection::Open,
            Connection::Open,
            Connection::Open,
        ],
        'F' => [
            Connection::Required,
            Connection::Required,
            Connection::Blocked,
            Connection::Blocked,
        ],
        'L' => [
            Connection::Required,
            Connection::Blocked,
            Connection::Blocked,
            Connection::Required,
        ],
        '7' => [
            Connection::Blocked,
            Connection::Required,
            Connection::Required,
            Connection::Blocked,
        ],
        'J' => [
            Connection::Blocked,
            Connection::Blocked,
            Connection::Required,
            Connection::Required,
        ],
        '|' => [
            Connection::Blocked,
            Connection::Required,
            Connection::Blocked,
            Connection::Required,
        ],
        '-' => [
            Connection::Required,
            Connection::Blocked,
            Connection::Required,
            Connection::Blocked,
        ],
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
    fn neighbor_mask(self: &Grid, (x, y): Coord) -> Mask {
        [
            self.cells
                .get(&(x + 1, y))
                .map_or(Connection::Blocked, |&c| outgoing_mask(c)[2]),
            self.cells
                .get(&(x, y + 1))
                .map_or(Connection::Blocked, |&c| outgoing_mask(c)[3]),
            self.cells
                .get(&(x - 1, y))
                .map_or(Connection::Blocked, |&c| outgoing_mask(c)[0]),
            self.cells
                .get(&(x, y - 1))
                .map_or(Connection::Blocked, |&c| outgoing_mask(c)[1]),
        ]
    }

    fn show(self: &Grid) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!("{}", match self.cells[&(x, y)] {
                    '|' => '│',
                    '-' => '─',
                    'F' => '┌',
                    '7' => '┐',
                    'L' => '└',
                    'J' => '┘',
                    '.' => '⋅',
                    '#' => ' ',
                    _ => panic!()
                });
            }
            println!("");
        }
    }

    fn step(self: &mut Grid) -> bool {
        let mut changed = false;
        for y in 0..self.height {
            for x in 0..self.width {
                let c = self.cells[&(x, y)];
                if c != '.' {
                    continue;
                }
                let mask = self.neighbor_mask((x, y));
                if let Some(new_c) = match mask {
                    [_, _, Connection::Blocked, Connection::Blocked] => Some('F'),
                    [Connection::Required, Connection::Required, _, _] => Some('F'),
                    [_, Connection::Blocked, Connection::Blocked, _] => Some('L'),
                    [Connection::Required, _, _, Connection::Required] => Some('L'),
                    [Connection::Blocked, _, _, Connection::Blocked] => Some('7'),
                    [_, Connection::Required, Connection::Required, _] => Some('7'),
                    [Connection::Blocked, Connection::Blocked, _, _] => Some('J'),
                    [_, _, Connection::Required, Connection::Required] => Some('J'),
                    [Connection::Required, _, Connection::Required, _] => Some('-'),
                    [_, Connection::Blocked, _, Connection::Blocked] => Some('-'),
                    [Connection::Blocked, _, Connection::Blocked, _] => Some('|'),
                    [_, Connection::Required, _, Connection::Required] => Some('|'),
                    _ => None,
                } {
                    // println!("adding {} at {:?}", new_c, (x, y));
                    changed = true;
                    self.cells.insert((x, y), new_c);
                }
            }
        }
        changed
    }

    fn cost(self: &Grid) -> i64 {
        let mut result = 0;
        for ((x, y), &c) in self.cells.iter() {
            let factor = 1000 * x + y + 1;

            result += trace_cost(c) * factor;
        }
        result
    }
}

fn part1(grid: &mut Grid) -> i64 {
    while grid.step() {
    }
    grid.cost()
}

fn part2(grid: &mut Grid) -> i64 {
    while grid.step() {
    }
    grid.show();
    println!("{} empty cells", grid.cells.iter().filter(|&(_, &c)| c == '.').count());
    grid.cost()
}
