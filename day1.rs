use std::fs::read_to_string;
use std::collections::HashMap;
use std::iter::FromIterator;

fn main() {
    let content = read_to_string("day1.txt").unwrap();
    let mut stats = HashMap::new();
    for line in content.lines() {
        let value: i64 = line.parse().unwrap();
        let found = stats.entry(value).or_insert(0);
        *found += 1;
    }
    let mut stats_vec = Vec::from_iter(stats.iter());
    let (top3, _, _) = stats_vec.select_nth_unstable_by_key(3, |(_k, v)| -*v);
    println!("part1={:?}", top3.into_iter().map(|(k, _v)| *k).product::<i64>());
    let (bottom3, _, _) = stats_vec.select_nth_unstable_by_key(3, |(_k, v)| *v);
    println!("part2={:?}", bottom3.into_iter().map(|(k, _v)| *k).product::<i64>());
}
