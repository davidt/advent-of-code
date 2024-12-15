use regex::Regex;
use std::fs::read_to_string;

#[derive(Copy, Clone, Debug)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(Debug)]
struct Machine {
    a: Point,
    b: Point,
    prize: Point,
}

fn divides_into(target: &Point, step: &Point) -> i64 {
    return (target.x / step.x).max(target.y / step.y);
}

fn mul(step: &Point, n: i64) -> Point {
    Point {
        x: step.x * n,
        y: step.y * n,
    }
}

fn add(p1: &Point, p2: &Point) -> Point {
    Point {
        x: p1.x + p2.x,
        y: p1.y + p2.y,
    }
}

fn solve_phase1(machine: &Machine) -> Option<i64> {
    let n_a = divides_into(&machine.prize, &machine.a);
    let n_b = divides_into(&machine.prize, &machine.b);

    let mut min_cost: Option<i64> = None;

    for i in 1..n_a {
        for j in 1..n_b {
            let a = mul(&machine.a, i);
            let b = mul(&machine.b, j);
            let t = add(&a, &b);

            if t.x == machine.prize.x && t.y == machine.prize.y {
                let cost = i * 3 + j;

                match min_cost {
                    Some(x) => min_cost = Some(x.min(cost)),
                    None => min_cost = Some(cost),
                }
            }
        }
    }

    min_cost
}

fn solve_phase2(machine: &Machine) -> Option<i64> {
    let ax = machine.a.x;
    let ay = machine.a.y;
    let bx = machine.b.x;
    let by = machine.b.y;
    let px = machine.prize.x;
    let py = machine.prize.y;

    let b_n = (py * ax - ay * px) / (by * ax - ay * bx);
    let a_n = (px - bx * b_n) / ax;

    if ((ax * a_n) + (bx * b_n) == px) && ((ay * a_n) + (by * b_n) == py) {
        Some(a_n * 3 + b_n)
    } else {
        None
    }
}

fn main() {
    let button_re = Regex::new(r"Button [A|B]: X\+(?P<x>\d+), Y\+(?P<y>\d+)").unwrap();
    let prize_re = Regex::new(r"Prize: X=(?P<x>\d+), Y=(?P<y>\d+)").unwrap();

    let lines: Vec<String> = read_to_string("input")
        .unwrap()
        .lines()
        .map(String::from)
        .collect();

    let machines: Vec<Machine> = lines
        .chunks(4)
        .map(|chunk| {
            let ac = button_re.captures(&chunk[0]).unwrap();
            let bc = button_re.captures(&chunk[1]).unwrap();
            let pc = prize_re.captures(&chunk[2]).unwrap();

            Machine {
                a: Point {
                    x: ac.name("x").unwrap().as_str().parse::<i64>().unwrap(),
                    y: ac.name("y").unwrap().as_str().parse::<i64>().unwrap(),
                },
                b: Point {
                    x: bc.name("x").unwrap().as_str().parse::<i64>().unwrap(),
                    y: bc.name("y").unwrap().as_str().parse::<i64>().unwrap(),
                },
                prize: Point {
                    x: pc.name("x").unwrap().as_str().parse::<i64>().unwrap(),
                    y: pc.name("y").unwrap().as_str().parse::<i64>().unwrap(),
                },
            }
        })
        .collect();

    let mut total_cost = 0;

    for machine in machines.iter() {
        let min_cost = solve_phase1(machine);
        total_cost += min_cost.unwrap_or(0);
    }

    println!("Total cost: {} tokens", total_cost);

    let converted: Vec<Machine> = machines
        .iter()
        .map(|machine| Machine {
            a: machine.a,
            b: machine.b,
            prize: add(
                &machine.prize,
                &Point {
                    x: 10000000000000,
                    y: 10000000000000,
                },
            ),
        })
        .collect();

    let mut converted_cost = 0;

    for machine in converted.iter() {
        let min_cost = solve_phase2(machine);
        converted_cost += min_cost.unwrap_or(0);
    }

    println!("Total cost: {} tokens", converted_cost);
}
