#![allow(unused)]
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::BinaryHeap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs::read_to_string;

fn main() {
    let sample = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    let sample_part1 = part1(&sample);
    println!("sample part1: {sample_part1}");
    assert_eq!(sample_part1, 3545);
//    let sample_part2 = part2(&sample);
//    println!("sample part2: {:?}", sample_part2);
//    assert_eq!(sample_part2, 0);

    let input = read_to_string("day11.txt").unwrap();

    println!("part1={:?}", part1(&input));
    // println!("part2={:?}", part2(&input));
}

fn part1(input: &str) -> i64 {
    let mut acc : i64 = 2026;
    fn parse(x: &str) -> i64 {
        x.parse().unwrap()
    }
    for line in input.lines() {
        println!("{line}");
        let words: Vec<&str> = line.split_ascii_whitespace().collect();
        match words[..] {
            ["acc", "=", "acc", "+", x, "if", "acc", "<", y] =>
                if acc < parse(y) { acc = acc + parse(x); }
            ["acc", "=", "acc", "-", x, "if", "acc", "<", y] =>
                if acc < parse(y) { acc = acc - parse(x); }
            ["acc", "=", x, "-", "acc"] =>
                { acc = parse(x) - acc }
            ["acc", "=", x, "-", "acc", "if", "acc", ">", y] =>
                if acc > parse(y) { acc = parse(x) - acc }
            ["acc", "=", x, "-", "acc", "if", "acc", "<", y] =>
                if acc < parse(y) { acc = parse(x) - acc }
            ["acc", "=", "acc", "+", x] =>
                { acc = acc + parse(x) }
            ["acc", "=", "acc", "+", x, "if", "acc", ">", y] =>
                if acc > parse(y) { acc = acc + parse(x) }
            _ => todo!(),
        }
        println!("acc = {acc}");
    }
    acc
}
