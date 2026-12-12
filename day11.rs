use std::collections::BTreeSet;
use std::fmt;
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
    let sample_part2 = part2(&sample);
    println!("sample part2: {:?}", sample_part2);
    assert_eq!(
        sample_part2,
        vec![
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507
        ]
        .len() as i64
    );

    let input = read_to_string("day11.txt").unwrap();

    println!("part1={:?}", part1(&input));
    println!("part2={:?}", part2(&input));
}

fn parse(x: &str) -> i64 {
    x.parse().unwrap()
}

fn part1(input: &str) -> i64 {
    apply(input, 2026)
}

fn compile(line: &str) -> Box<dyn Fn(i64) -> i64> {
    let words: Vec<&str> = line.split_ascii_whitespace().collect();
    match words[..] {
        ["acc", "=", "acc", "+", x] => {
            let x = parse(x);
            Box::new(move |acc| acc + x)
        }
        ["acc", "=", x, "-", "acc"] => {
            let x = parse(x);
            Box::new(move |acc| x - acc)
        }
        ["acc", "=", "acc", "+", x, "if", "acc", "<", y] => {
            let (x, y) = (parse(x), parse(y));
            Box::new(move |acc| if acc < y { acc + x } else { acc })
        }
        ["acc", "=", "acc", "+", x, "if", "acc", ">", y] => {
            let (x, y) = (parse(x), parse(y));
            Box::new(move |acc| if acc > y { acc + x } else { acc })
        }
        ["acc", "=", x, "-", "acc", "if", "acc", "<", y] => {
            let (x, y) = (parse(x), parse(y));
            Box::new(move |acc| if acc < y { x - acc } else { acc })
        }
        ["acc", "=", x, "-", "acc", "if", "acc", ">", y] => {
            let (x, y) = (parse(x), parse(y));
            Box::new(move |acc| if acc > y { x - acc } else { acc })
        }
        _ => todo!(),
    }
}

fn apply(input: &str, acc: i64) -> i64 {
    let mut acc: i64 = acc;
    for line in input.lines() {
        let compiled = compile(line);
        acc = compiled(acc)
    }
    acc
}

#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
struct Interval {
    min: i64,
    max: i64,
}

impl fmt::Debug for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}..{}]", self.min, self.max)
    }
}

impl Interval {
    fn between(min: i64, max: i64) -> Interval {
        Interval { min: min, max: max }
    }

   fn add(&self, offset: i64) -> Interval {
        Interval {
            min: self.min.saturating_add(offset),
            max: self.max.saturating_add(offset),
        }
    }

    fn sub_from(&self, offset: i64) -> Interval {
        Interval {
            min: offset.saturating_sub(self.max),
            max: offset.saturating_sub(self.min),
        }
    }

    fn split(&self, boundary: i64) -> (Option<Interval>, Option<Interval>) {
        if boundary <= self.min {
            return (None, Some(*self));
        }
        if boundary > self.max {
            return (Some(*self), None);
        }
        (
            Some(Interval {
                min: self.min,
                max: boundary - 1,
            }),
            Some(Interval {
                min: boundary,
                max: self.max,
            }),
        )
    }

    fn sample(&self, count: i64) -> Vec<i64> {
        let mut result = BTreeSet::<i64>::new();
        result.insert(self.min);
        if count > 2 {
            let step = ((self.max - self.min) / (count - 1)).max(1);
            let mut n = self.min;
            while n < self.max {
                n += step;
                if n < self.max {
                    result.insert(n);
                }
            }
        }
        result.insert(self.max);
        result.iter().copied().collect()
    }

    fn merge(intervals: BTreeSet<Interval>) -> BTreeSet<Interval> {
        let mut new_intervals = BTreeSet::<Interval>::new();
        let mut cur_interval: Option<Interval> = None;
        for interval in intervals.iter() {
            match cur_interval {
                None => {
                    cur_interval = Some(*interval);
                }
                Some(cur) => {
                    if cur.max + 1 >= interval.min {
                        cur_interval = Some(Interval::between(cur.min, cur.max.max(interval.max)));
                    } else {
                        new_intervals.insert(cur);
                        cur_interval = Some(*interval);
                    }
                }
            }
        }
        new_intervals.insert(cur_interval.unwrap());
        new_intervals
    }

    fn len(&self) -> i64 {
        self.max - self.min + 1
    }

    fn total_len(intervals: &BTreeSet<Interval>) -> i64 {
        intervals.iter().map(|interval| interval.len()).sum()
    }
}

fn part2(input: &str) -> i64 {
    let goal = 2026;
    let mut intervals: BTreeSet<Interval> = [Interval::between(goal, goal)].into();
    let mut program_tail : Box<dyn Fn (i64)->i64> = Box::new(|x: i64| x);
    for (n, line) in input.lines().collect::<Vec<_>>().into_iter().enumerate().rev() {
        println!("{n} {line}");
        let compiled_line = compile(line);
        program_tail = Box::new(move |x| program_tail(compiled_line(x)));
        let words: Vec<&str> = line.split_ascii_whitespace().collect();
        intervals = match words[..] {
            ["acc", "=", x, op, "acc", "if", "acc", "<", y] |
            ["acc", "=", "acc", op, x, "if", "acc", "<", y] => {
                let x = parse(x);
                let y = parse(y);
                let mut new_intervals = BTreeSet::<Interval>::new();
                for interval in intervals {
                    match interval.split(y) {
                        (_, Some(i)) => {
                            new_intervals.insert(i);
                        }
                        _ => {}
                    }

                    let new_interval = match op {
                        "-" => interval.sub_from(x),
                        "+" => interval.add(-x),
                        _ => panic!()
                    };
                    match new_interval.split(y) {
                        (Some(i), _) => {
                            new_intervals.insert(i);
                        }
                        _ => {}
                    }
                }
                new_intervals
            }
            ["acc", "=", "acc", op, x, "if", "acc", ">", y] |
            ["acc", "=", x, op, "acc", "if", "acc", ">", y] => {
                let x = parse(x);
                let y = parse(y);
                let mut new_intervals = BTreeSet::<Interval>::new();
                for interval in intervals {
                    match interval.split(y + 1) {
                        (Some(i), _) => {
                            new_intervals.insert(i);
                        }
                        _ => {}
                    }

                    let new_interval = match op {
                        "-" => interval.sub_from(x),
                        "+" => interval.add(-x),
                        _ => panic!()
                    };
                    match new_interval.split(y + 1) {
                        (_, Some(i)) => {
                            new_intervals.insert(i);
                        }
                        _ => {}
                    }
                }
                new_intervals
            }
            ["acc", "=", "acc", op, x] |
            ["acc", "=", x, op, "acc"] => {
                let x = parse(x);
                intervals
                    .into_iter()
                    .map(|interval| match op {
                        "-" => interval.sub_from(x),
                        "+" => interval.add(-x),
                        _ => panic!()
                    })
                    .collect()
            }
            _ => panic!(),
        };
        // println!("{:?} intervals before merge", intervals.len());
        intervals = Interval::merge(intervals);
        if false {
            // println!("{:?}", intervals);
            for interval in intervals.iter() {
                let out_left = program_tail(interval.min - 1);
                let out_right = program_tail(interval.max + 1);
                let samples = interval
                    .sample(4)
                    .into_iter()
                    .map(|target| program_tail(target))
                    .collect::<Vec<i64>>();
                // println!(
                //     "[{}..{}] -> ({}){:?}({})",
                //     interval.min, interval.max, out_left, samples, out_right
                // );
                assert!(out_left != goal);
                assert!(out_right != goal);
                assert!(samples.iter().all(|&x| x == goal));
            }
        }
        println!("{:?} intervals, {} total", intervals.len(), Interval::total_len(&intervals));
    }
    Interval::total_len(&intervals)
}
