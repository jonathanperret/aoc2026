use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::read_to_string;

type Light = (i64, Vec<i64>);
type Point = (i64, i64);
type Grid = HashMap<i64, Point>;

fn main() {
    let sample = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
    println!("sample part1={:?}", part1(&parse(&sample)));
    println!(
        "sample part2={:?}",
        part2(&parse(&sample), &vec![(11, 20), (10, 22), (12, 20)], 7)
    );

    let input = read_to_string("day6.txt").unwrap();

    println!("part1={:?}", part1(&parse(&input)));
    println!(
        "part2={:?}",
        part2(&parse(&input), &vec![(47, 30), (29, 59), (56, 35)], 2026)
    );
}

fn parse(input: &str) -> Vec<Light> {
    input
        .lines()
        .map(|line| {
            let (id, others) = line.split_once("-").unwrap();
            (
                id.parse().unwrap(),
                others
                    .split(",")
                    .map(|other| other.parse().unwrap())
                    .collect(),
            )
        })
        .collect()
}

fn part1(lights: &Vec<Light>) -> i64 {
    let grids = build_grids(&lights);
    let grid = &grids[0];
    let (height, width) = grid.values().max().unwrap();
    // println!("grid size: {height},{width}");
    let center = (height / 2, width / 2);
    let (center_id, _) = grid.iter().find(|&(_, &pos)| pos == center).unwrap();
    *center_id
}

fn add((i1, j1): &Point, (i2, j2): &Point) -> Point {
    (i1 + i2, j1 + j2)
}

fn sub((i1, j1): &Point, (i2, j2): &Point) -> Point {
    (i1 - i2, j1 - j2)
}

fn part2(lights: &Vec<Light>, checks: &Vec<Point>, query: i64) -> Point {
    let grids = build_grids(&lights);
    'grid: for grid in grids {
        let grid_1 = grid[&1];
        let check_1 = checks[0];
        let offset = sub(&check_1, &grid_1);
        for id in 1..=3 {
            let offset_grid_p = add(&grid[&(id as i64)], &offset);
            let check_p = checks[id - 1];
            if offset_grid_p != check_p {
                // println!(
                //     "mismatch at {id}: expected {:?}, got {:?}",
                //     check_p, offset_grid_p
                // );
                continue 'grid;
            }
        }
        return add(&grid[&query], &offset);
    }
    todo!();
}

fn build_grids(lights: &Vec<Light>) -> Vec<Grid> {
    let mut connections = HashSet::<Point>::new();
    let mut neighbors = HashMap::<i64, Vec<i64>>::new();
    for (id, others) in lights {
        for other in others {
            connections.insert((*id, *other));
            connections.insert((*other, *id));
        }
    }
    for (id, other) in connections.iter() {
        neighbors.entry(*id).or_default().push(*other);
    }
    let mut grids = Vec::<Grid>::new();
    for (corner, _) in neighbors.iter().filter(|(_, others)| others.len() == 2) {
        let mut placed = Grid::new();
        placed.insert(*corner, (0, 0));
        let mut row_start: i64 = *corner;
        let mut row_current: i64 = row_start;

        // scan first row
        let mut row = 0;
        let mut col = 0;
        loop {
            if let Some(row_next) = neighbors[&row_current]
                .iter()
                .find(|n| neighbors[n].len() <= 3 && !placed.contains_key(n))
            {
                placed.insert(*row_next, (row, col + 1));
                col += 1;
                if neighbors[row_next].len() == 3 {
                    row_current = *row_next;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        let next_row_start = neighbors[&row_start]
            .iter()
            .find(|n| !placed.contains_key(n))
            .unwrap();
        row_start = *next_row_start;
        placed.insert(row_start, (row + 1, 0));
        row_current = row_start;

        // scan rows
        loop {
            row += 1;
            // scan row
            let mut col = 0;
            loop {
                if let Some(row_next) = neighbors[&row_current].iter().find(|n| {
                    if !placed.contains_key(n) {
                        let placed_neighbor_count = neighbors[n]
                            .iter()
                            .filter(|n2| placed.contains_key(n2))
                            .count();
                        return placed_neighbor_count == 2;
                    }
                    false
                }) {
                    placed.insert(*row_next, (row, col + 1));
                    row_current = *row_next;
                    col += 1;
                } else {
                    break;
                }
            }
            if let Some(next_row_start) = neighbors[&row_start]
                .iter()
                .find(|n| !placed.contains_key(n))
            {
                row_start = *next_row_start;
                placed.insert(row_start, (row + 1, 0));
                row_current = row_start;
            } else {
                break;
            }
        }
        assert!(placed.len() == neighbors.len());
        let mut flipped = HashMap::new();
        for (id, (row, col)) in &placed {
            flipped.insert(*id, (*col, *row));
        }
        grids.push(placed);
        grids.push(flipped);
    }
    grids
}
