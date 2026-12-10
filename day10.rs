#![allow(unused)]
use std::collections::BTreeMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs::read_to_string;

type Coord = (i64, i64);
#[derive(Clone, Debug)]
struct Grid {
    width: i64,
    height: i64,
    cells: BTreeMap<Coord, char>,
    robots: Vec<Coord>,
    shelters: Vec<Coord>,
}
type Mask = [bool; 4];

fn main() {
    let sample = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
    let sample_part1 = part1(&sample);
    println!("sample part1: {sample_part1}");
    assert_eq!(sample_part1, 48384);
    // let sample_part2 = part2(&Grid::parse(&sample));
    // println!("sample part2: {:?}", sample_part2);
    // assert_eq!(sample_part2, 2663193);

    let input = read_to_string("day10.txt").unwrap();

    println!("part1={:?}", part1(&input));
    // println!("part2={:?}", part2(&Grid::parse(&input)));
}

impl Grid {
    fn parse(input: &str) -> Self {
        let cells: BTreeMap<Coord, char> = input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .map(move |(x, c)| ((x as i64, y as i64), c))
            })
            .collect();
        let mut width: i64 = 0;
        let mut height: i64 = 0;
        for ((x, y), _) in cells.iter() {
            height = height.max(*y + 1);
            width = width.max(*x + 1);
        }
        let robots = cells
            .iter()
            .filter_map(|(&p, &c)| if c == '@' { Some(p) } else { None })
            .collect();
        let shelters = cells
            .iter()
            .filter_map(|(&p, &c)| if c == 'S' { Some(p) } else { None })
            .collect();
        Grid {
            width: width,
            height: height,
            cells: cells,
            robots: robots,
            shelters: shelters,
        }
    }

    fn neighbor_mask(self: &Grid, (x, y): Coord) -> Mask {
        let neighbors = [(x + 1, y), (x, y + 1), (x - 1, y), (x, y - 1)];
        let mut result: Mask = [false; 4];
        for dir in 0..4 {
            let neighbor = neighbors[dir];
            let neighbor_c = self.cells.get(&neighbor);
            result[dir] = match (neighbor_c) {
                Some('#') => false,
                Some('.' | '@' | 'S') => true,
                _ => panic!(),
            }
        }
        result
    }

    fn show(self: &Grid) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!(
                    "{}",
                    match self.cells.get(&(x, y)) {
                        Some('#') => '█',
                        Some('.') => '⋅',
                        Some(&c) => c,
                        None => ' ',
                    }
                );
            }
            println!("");
        }
    }

    fn solve_robot(self: &Grid, start: Coord) -> i64 {
        let mut visited = HashSet::<Coord>::from([start]);
        let mut edge = HashSet::<Coord>::from([start]);
        let mut steps = 0;
        loop {
            steps += 1;
            let mut new_edge = HashSet::<Coord>::new();
            for (x, y) in edge {
                let neighbors = [(x + 1, y), (x, y + 1), (x - 1, y), (x, y - 1)];
                for n in neighbors {
                    match self.cells.get(&n) {
                        Some('S') => {
                            println!("{start:?} to {n:?} in {steps} steps");
                            return steps;
                        }
                        Some('.') => {
                            if !visited.contains(&n) {
                                new_edge.insert(n);
                            }
                        }
                        _ => {}
                    }
                }
            }
            edge = new_edge;
        }
    }

    fn solve(self: &Grid) -> i64 {
        self.robots.iter()
            .map(|&p| self.solve_robot(p))
            .sum()
    }
}

fn part1(input: &str) -> i64 {
    let blocks: Vec<&str> = input.split("\n\n").collect();
    let grids: Vec<Grid> = blocks.into_iter().map(Grid::parse).collect();
    let mut result: i64 = 1;
    for grid in grids {
        grid.show();
        result *= grid.solve();
    }
    result
}
