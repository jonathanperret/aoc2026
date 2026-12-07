use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::read_to_string;

type Point = (i64, i64);
type Name = String;
type Equation = HashMap<Name, i64>;

fn main() {
    let input = read_to_string("day7.txt").unwrap();

    println!("part1={:?}", part1(&parse(&input)));
    println!("part2={:?}", part2(&parse(&input)));
}

fn pt_add((x1, y1): &Point, (x2, y2): &Point) -> Point {
    (x1 + x2, y1 + y2)
}

fn pt_mult((x, y): &Point, n: i64) -> Point {
    (x * n, y * n)
}

fn part1(equations: &Vec<Equation>) -> Point {
    solve(equations, "SHOVEL")
}

fn eq_mult(equation: &Equation, f: i64) -> Equation {
    equation
        .iter()
        .map(|(k, v)| (k.to_string(), v * f))
        .collect()
}

fn eq_div(equation: &Equation, f: i64) -> Equation {
    equation
        .iter()
        .map(|(k, v)| (k.to_string(), v / f))
        .collect()
}

fn gcd(a: &i64, b: &i64) -> i64 {
    let (mut x, mut y) = (*a, *b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    x
}

fn eq_sum(eq1: &Equation, eq2: &Equation) -> Equation {
    let mut result = Equation::new();
    for var in eq1.keys() {
        let val = eq1.get(var).unwrap_or(&0) + eq2.get(var).unwrap_or(&0);
        if val != 0 {
            result.insert(var.to_string(), val);
        }
    }
    for var in eq2.keys() {
        if !result.contains_key(var) {
            let val = eq1.get(var).unwrap_or(&0) + eq2.get(var).unwrap_or(&0);
            if val != 0 {
                result.insert(var.to_string(), val);
            }
        }
    }
    result
}

fn eq_reduce(eq: &Equation) -> Equation {
    let eqgcd = eq.values().copied().reduce(|a, b| gcd(&a, &b)).unwrap();
    eq_div(&eq, eqgcd)
}

fn part2(equations: &Vec<Equation>) -> Point {
    solve(equations, "X")
}

fn solve(equations: &Vec<Equation>, target: &str) -> Point {
    let mut equations = equations.clone();
    let mut variables = HashSet::<Name>::new();
    equations.iter().for_each(|e| {
        e.keys().for_each(|name| {
            if !name.starts_with("_") {
                variables.insert(name.clone());
            }
        });
    });
    let mut src_eqs = HashSet::<usize>::new();
    let mut eliminated = HashSet::<Name>::new();

    for target_var in variables.iter() {
        let eqs2 = equations.clone();
        if let Some((src_eq_i, src_eq)) = eqs2
            .iter()
            .enumerate()
            .find(|(i, e)| !src_eqs.contains(i) && e.contains_key(target_var))
        {
            src_eqs.insert(src_eq_i);
            let src_target_val = src_eq.get(target_var).unwrap();
            for dst_eq_i in 0..equations.len() {
                if src_eq_i == dst_eq_i {
                    continue;
                }
                let dst_eq = &mut equations[dst_eq_i];
                if let Some(dst_target_val) = dst_eq.clone().get(target_var) {
                    let mult_src_eq = eq_mult(src_eq, -*dst_target_val);
                    let mult_dst_eq = eq_mult(dst_eq, *src_target_val);
                    let sum_dst_eq = eq_sum(&mult_src_eq, &mult_dst_eq);
                    *dst_eq = eq_reduce(&sum_dst_eq);
                    assert!(!dst_eq.contains_key(target_var));
                }
            }
            assert!(
                equations
                    .iter()
                    .filter(|e| e.contains_key(target_var))
                    .count()
                    == 1
            );
            eliminated.insert(target_var.to_string());
        }
    }
    for name in eliminated.iter() {
        assert!(equations.iter().filter(|e| e.contains_key(name)).count() == 1);
    }

    let mut values = HashMap::<Name, Point>::new();
    values.insert("_i".to_string(), (1, 0));
    values.insert("_j".to_string(), (0, 1));
    while !values.contains_key(target) {
        for eq in equations.iter() {
            if eq
                .keys()
                .cloned()
                .filter(|k| !values.contains_key(k))
                .count()
                == 1
            {
                let (name, div) = eq
                    .iter()
                    .find(|&(k, _)| !values.contains_key(k))
                    .unwrap();
                let mut sum: Point = (0, 0);
                for (k, v) in eq {
                    if k != name {
                        let multed = pt_mult(&values[k], *v);

                        sum = pt_add(&sum, &multed);
                    }
                }
                let rem = (sum.0 % *div, sum.1 % *div);
                if rem == (0, 0) {
                    let pos = (sum.0 / *div, sum.1 / *div);
                    values.insert(name.to_string(), pos);
                } else {
                    println!("non-int {}:{:?}/{:?}", name, sum, div);
                }

            }
        }
    }

    values[target]
}

fn parse(input: &str) -> Vec<Equation> {
    input
        .lines()
        .map(|line| {
            let words: Vec<&str> = line.split(" ").collect();
            match words[..] {
                [name, "is", "at", coords] => {
                    let coords: Vec<i64> = coords.split(",").map(|w| w.parse().unwrap()).collect();
                    HashMap::from_iter([
                        (name.to_string(), 1),
                        ("_i".to_string(), -coords[0]),
                        ("_j".to_string(), -coords[1]),
                    ])
                }
                [name, "is", "between", left, "and", right] => HashMap::from_iter([
                    (name.to_string(), 2),
                    (left.to_string(), -1),
                    (right.to_string(), -1),
                ]),
                [name, "is", offset, "from", other] => {
                    let offset: Vec<i64> = offset.split(",").map(|w| w.parse().unwrap()).collect();
                    HashMap::from_iter([
                        (name.to_string(), 1),
                        (other.to_string(), -1),
                        ("_i".to_string(), -offset[0]),
                        ("_j".to_string(), -offset[1]),
                    ])
                }
                _ => panic!(),
            }
        })
        .collect()
}
