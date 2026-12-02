use std::collections::HashMap;
use std::fs::read_to_string;

const COLORS: &str = "roygbv";

fn main() {
    let content = read_to_string("day2.txt").unwrap();
    let colors: Vec<_> = content.chars().map_while(|ch| COLORS.find(ch)).collect();
    println!("part1={:?}", part1(&colors));
    println!("part2={:?}", part2(&colors));
}

fn distance_to(from_color: usize, to_color: usize) -> usize {
    let distance = (to_color + 6 - from_color) % 6;
    if distance == 0 {
        6
    } else {
        distance
    }
}

fn part1(colors: &Vec<usize>) -> usize {
    let mut last_color = 0;
    let mut traveled = 0;
    for &target_color in colors {
        traveled += distance_to(last_color, target_color);
        last_color = target_color;
    }
    traveled
}

fn part2(colors: &Vec<usize>) -> usize {
    let mut stats = HashMap::<usize, usize>::new();
    for &color in colors {
        *stats.entry(color).or_insert(0) += 1;
    }
    let mut last_color = 0;
    let mut traveled = 0;
    for n in (1..7).rev() {
        let next_color = n % 6;
        if stats.contains_key(&next_color) {
            traveled += distance_to(last_color, next_color);
            last_color = next_color;
            traveled += (stats[&next_color] - 1) * 6;
        }
    }
    traveled
}
