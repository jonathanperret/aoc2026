#![allow(unused)]
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::BinaryHeap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs::read_to_string;

type Coord = (i64, i64);
#[derive(Clone, Debug)]
struct Grid {
    width: i64,
    height: i64,
    cells: BTreeSet<Coord>,
    robots: Vec<Coord>,
    shelters: Vec<Coord>,
    shelter_distances: BTreeMap<Coord, i64>,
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
    let sample_part2 = part2(&sample, vec![21, 16, 34]);
    println!("sample part2: {:?}", sample_part2);
    assert_eq!(sample_part2, 21 * 16 * 34);

    let input = read_to_string("day10.txt").unwrap();

    println!("part1={:?}", part1(&input));
    println!("part2={:?}", part2(&input, vec![26, 25, 35, 56, 467]));
}

struct BfsSearch {
    grid: Grid,
    visited: BTreeSet<Vec<Coord>>,
    frontier: BTreeSet<Vec<Coord>>,
    steps: i64,
}

impl BfsSearch {
    fn advance(&mut self) {
        self.steps += 1;
        let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        let mut new_frontier = BinaryHeap::new();
        for robots in self.frontier.iter() {
            for (dx, dy) in directions {
                // let mut sheltered = 0;
                let mut new_robots = Vec::<Coord>::new();
                for &(x, y) in robots.iter() {
                    let mut new_pos = (x + dx, y + dy);
                    if !self.grid.cells.contains(&new_pos) {
                        new_pos = (x, y);
                    }
                    new_robots.push(new_pos);
                }
                if !self.visited.contains(&new_robots) {
                    self.visited.insert(new_robots.clone());

                    new_frontier.push((-self.grid.max_min_steps(&new_robots), new_robots));
                }
            }
        }
        assert!(!new_frontier.is_empty());
        self.frontier = BTreeSet::<Vec<Coord>>::new();
        let mut min = i64::MAX;
        let mut max = 0;
        let BEAM_SEARCH_CUTOFF = 10000;
        for i in 0..new_frontier.len().min(BEAM_SEARCH_CUTOFF) {
            let (s, p) = new_frontier.pop().unwrap();
            self.frontier.insert(p);
            min = min.min(-s);
            max = max.max(-s);
        }
        println!("range {min}..{max}");
    }
}

impl Grid {
    fn parse(input: &str) -> Self {
        let mut cells = BTreeSet::<Coord>::new();
        let mut width: i64 = 0;
        let mut height: i64 = 0;
        let mut robots = Vec::<Coord>::new();
        let mut shelters = Vec::<Coord>::new();
        for (y, line) in input.lines().enumerate() {
            height = height.max(y as i64 + 1);
            for (x, c) in line.chars().enumerate() {
                let p = (x as i64, y as i64);
                width = width.max(x as i64 + 1);
                if c == '#' {
                    continue;
                }
                cells.insert(p);
                match c {
                    '@' => {
                        robots.push(p);
                    }
                    'S' => {
                        shelters.push(p);
                    }
                    _ => {}
                }
            }
        }
        let mut grid = Grid {
            width: width,
            height: height,
            cells: cells,
            robots: robots,
            shelters: shelters,
            shelter_distances: BTreeMap::<Coord, i64>::new(),
        };
        grid.compute_shelter_distances();
        grid
    }

    fn show(self: &Grid) {
        self.show_state(&vec![], &self.robots);
    }

    fn show_state(self: &Grid, old_robots: &Vec<Coord>, robots: &Vec<Coord>) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!(
                    "{}",
                    match self.cells.contains(&(x, y)) {
                        true if robots.contains(&(x, y)) => '@',
                        true if old_robots.contains(&(x, y)) => '*',
                        true =>
                            if let d = self.shelter_distances[&(x, y)]
                                && d <= 0
                            {
                                d.to_string().chars().next().unwrap()
                            } else {
                                '⋅'
                            },
                        false => '█',
                    }
                );
            }
            println!("");
        }
        println!(
            "score: {} min: {}",
            self.max_min_steps_sum(robots),
            self.max_min_steps(robots)
        );
    }

    fn max_min_steps(&self, robots: &Vec<Coord>) -> i64 {
        robots
            .iter()
            .map(|p| self.shelter_distances[p])
            .max()
            .unwrap()
    }

    fn max_min_steps_sum(&self, robots: &Vec<Coord>) -> i64 {
        robots.iter().map(|p| self.shelter_distances[p]).sum()
    }

    fn compute_shelter_distances(&mut self) {
        for &s in self.shelters.iter() {
            self.shelter_distances.insert(s, 0);
        }
        let mut queue = VecDeque::<Coord>::from(self.shelters.clone());
        while let Some(p) = queue.pop_front() {
            let &dist = self.shelter_distances.get(&p).unwrap_or(&0);
            let (x, y) = p;
            let neighbors = [(x + 1, y), (x, y + 1), (x - 1, y), (x, y - 1)];
            for n in neighbors {
                if self.cells.contains(&n) {
                    if !self.shelter_distances.contains_key(&n) {
                        self.shelter_distances.insert(n, dist + 1);
                        queue.push_back(n);
                    }
                }
            }
        }
    }

    fn solve(self: &Grid) -> i64 {
        self.robots
            .iter()
            .map(|&p| {
                let steps = self.shelter_distances[&p];
                println!("{p:?} sheltered in {steps} steps");
                steps
            })
            .sum()
    }

    fn solve_bfs(self: &Grid) -> i64 {
        let mut search = BfsSearch {
            grid: self.clone(),
            visited: BTreeSet::<Vec<Coord>>::from([self.robots.clone()]),
            frontier: BTreeSet::<Vec<Coord>>::from([self.robots.clone()]),
            steps: 0,
        };
        loop {
            search.advance();
            println!(
                "{},{},{}",
                search.steps,
                search.visited.len(),
                search.frontier.len()
            );
            if search.frontier.contains(&self.shelters) {
                println!("solved: {} steps", search.steps);
                return search.steps;
            }
        }
    }
}

fn part1(input: &str) -> i64 {
    let grids: Vec<Grid> = input.split("\n\n").map(Grid::parse).collect();
    let mut result: i64 = 1;
    for grid in grids {
        grid.show();
        result *= grid.solve();
    }
    result
}

fn part2(input: &str, known_results: Vec<i64>) -> i64 {
    let grids: Vec<Grid> = input.split("\n\n").map(Grid::parse).collect();
    let mut result: i64 = 1;

    for (i, grid) in grids.iter().enumerate() {
        grid.show();
        let len = grid.solve_bfs();
        if i < known_results.len() {
            assert_eq!(len, known_results[i]);
        }
        result *= len;
    }
    result
}
