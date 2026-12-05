use std::fs::read_to_string;
use std::collections::HashSet;

fn main() {
    let sample = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    println!("sample part1={:?}", part1(&parse(&sample)));
    println!("sample part2={:?}", part2(&parse(&sample)));

    let input = read_to_string("day5.txt").unwrap();

    println!("part1={:?}", part1(&parse(&input)));
    println!("part2={:?}", part2(&parse(&input)));
}

fn parse(input: &str) -> Vec<&str> {
    input.trim()
        .split(" ")
        .map(|s| s.trim_matches(&['[', ']']))
        .collect()
}

fn part1(buttons: &Vec<&str>) -> usize {
    let mut total = 0;
    let mut results = HashSet::new();
    for b1 in buttons {
        for b2 in buttons {
            for b3 in buttons {
                let mut display = 0;

                display = push(display, b1);
                display = push(display, b2);
                display = push(display, b3);

                if results.insert(display) {
                    total += display;
                }
            }
        }
    }
    total
}

fn part2(buttons: &Vec<&str>) -> usize {
    let mut total = 0;
    let mut results = HashSet::new();
    let mut edge = vec![0];
    results.insert(0);
    while !edge.is_empty() {
        let display = edge.pop().unwrap();
        for button in buttons {
            let new_display = push(display, button);
            if results.insert(new_display) {
                edge.push(new_display);
                total += new_display;
            }
        }
    }
    total
}

fn push<'a>(display: usize, button: &str) -> usize {
    let button_chars: Vec<_> = button.chars().collect();
    let new_display = match button_chars[0] {
        '0'..='9' if button.len() == 1 => {
            let digit: usize = button.parse().unwrap();
            display * 10 + digit
        },
        '0'..='9' => {
            let from = &button[0..1];
            let to = &button[3..4];
            display.to_string().replace(from, to).parse().unwrap()
        }
        '*' => {
            let value: usize = button[1..].parse().unwrap();
            display * value
        }
        '/' => {
            let value: usize = button[1..].parse().unwrap();
            display / value
        }
        'o' => {
            format!("{:o}", display).parse().unwrap()
        }
        'b' => {
            display / 10
        }
        _ => todo!(),
    };
    if new_display < 10000 {
        new_display
    } else {
        display
    }
}
