use std::fs::read_to_string;

type Parameters = (String, usize, usize);

fn main() {
    let sample = "Seed: abcde
Password start: 60
Password length: 8";
    let sample_part1 = part1(&parse(&sample));
    let sample_part2 = part2(&parse(&sample));
    println!("sample part1: {:?}", sample_part1);
    assert!(sample_part1 == "dceacbed");
    println!("sample part2: {:?}", sample_part2);
    assert!(sample_part2 == "edebcaac");

    let input = read_to_string("day8.txt").unwrap();

    println!("part1={:?}", part1(&parse(&input)));
    println!("part2={:?}", part2(&parse(&input)));
}

fn parse(input: &str) -> Parameters {
    let lines: Vec<&str> = input
        .lines()
        .map(|line| line.rsplit_once(" ").unwrap().1)
        .collect();
    match lines[..] {
        [s, st, l] => (s.to_string(), st.parse().unwrap(), l.parse().unwrap()),
        _ => panic!(),
    }
}

fn part1(parameters: &Parameters) -> String {
    solve(parameters)
}

fn part2((seed, start, length): &Parameters) -> String {
    solve(&(seed.clone(), start + 100000000000000, *length))
}

fn find_c(s: usize, x: usize) -> usize {
    if x <= s {
        x
    } else {
        let y = (x - s) as f64;
        let n = (((8.0 * y + 1.0).sqrt() - 1.0) / 2.0).ceil() as usize;
        let l = s + n * (n + 1) / 2;
        let x2 = n + l - x;
        find_c(s, x2)
    }
}

fn solve(&(ref seed, start, length): &Parameters) -> String {
    let s = seed.len();
    let seed_chars = seed.chars().collect::<Vec<_>>();
    let mut result = String::new();
    for i in 0..length {
        let c = find_c(s, start + i);
        let ch = seed_chars[c - 1];
        result.push(ch);
    }

    result
}
