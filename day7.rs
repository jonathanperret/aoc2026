use std::collections::HashMap;
use std::fmt::Debug;
use std::fs::read_to_string;

type Point = (i64, i64);
type Name = String;
#[derive(Debug)]
enum Instruction {
    At(Point),
    Between(Name, Name),
    Offset(Name, Point),
}
type Instructions = HashMap<Name, Vec<Instruction>>;

fn main() {
    //    let sample = "7-8
    //";
    //    println!("sample part1={:?}", part1(&parse(&sample)));

    let input = read_to_string("day7.txt").unwrap();

    println!("part1={:?}", part1(&parse(&input)));
    println!("part2={:?}", part2(&parse(&input)));
}

fn add((x1, y1): &Point, (x2, y2): &Point) -> Point {
    (x1 + x2, y1 + y2)
}

fn sub((x1, y1): &Point, (x2, y2): &Point) -> Point {
    (x1 - x2, y1 - y2)
}

fn div((x, y): &Point, n: i64) -> Point {
    (x / n, y / n)
}

fn part1(instructions: &Instructions) -> Point {
    resolve(instructions, "SHOVEL")
}

fn part2(instructions: &Instructions) -> Point {
    resolve(instructions, "X")
}

fn resolve(instructions: &Instructions, target: &str) -> Point {
    let mut locations = HashMap::<Name, Point>::new();

    while !locations.contains_key(target) {
        let before = locations.len();
        for (name, instrs) in instructions {
            for instruction in instrs {
                //println!("{:?}", instruction);
                match instruction {
                    Instruction::At(pos) => {
                        locations.insert(name.to_string(), *pos);
                    }
                    Instruction::Offset(other, offset) => {
                        match (locations.get(name), locations.get(other)) {
                            (None, Some(other_pos)) => {
                                locations.insert(name.to_string(), add(other_pos, offset));
                            }
                            (Some(pos), None) => {
                                locations.insert(other.to_string(), sub(pos, offset));
                            }
                            _ => {}
                        }
                    }
                    Instruction::Between(left, right) => match (
                        locations.get(name),
                        locations.get(left),
                        locations.get(right),
                    ) {
                        (None, Some(left_pos), Some(right_pos)) => {
                            locations.insert(name.to_string(), div(&add(left_pos, right_pos), 2));
                        }
                        (Some(pos), None, Some(right_pos)) => {
                            locations.insert(left.to_string(), add(pos, &sub(right_pos, pos)));
                        }
                        (Some(pos), Some(left_pos), None) => {
                            locations.insert(right.to_string(), add(pos, &sub(pos, left_pos)));
                        }
                        _ => {}
                    },
                }
            }
        }
        println!("{:?}", locations.len());
        if locations.len() == before {
            break;
        }
    }

    locations[target]
}

fn parse(input: &str) -> Instructions {
    let mut instructions = Instructions::new();
    input.lines().for_each(|line| {
        let words: Vec<&str> = line.split(" ").collect();
        let name = words[0].to_string();
        let instruction = match words[2] {
            "at" => {
                let coords: Vec<i64> = words[3].split(",").map(|w| w.parse().unwrap()).collect();
                Instruction::At((coords[0], coords[1]))
            }
            "between" => Instruction::Between(words[3].to_string(), words[5].to_string()),
            _ => {
                let coords: Vec<i64> = words[2].split(",").map(|w| w.parse().unwrap()).collect();
                Instruction::Offset(words[4].to_string(), (coords[0], coords[1]))
            }
        };
        instructions.entry(name).or_default().push(instruction);
    });
    instructions
}
