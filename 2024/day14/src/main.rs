use regex::Regex;
use std::collections::HashSet;
use std::fs::read_to_string;

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Robot {
    position: Point,
    velocity: Point,
}

fn solve(robots: &Vec<Robot>, w: i32, h: i32, t: i32) -> Vec<Point> {
    robots
        .iter()
        .map(|robot| {
            let mut nx = (robot.position.x + (robot.velocity.x * t)) % w;
            let mut ny = (robot.position.y + (robot.velocity.y * t)) % h;

            if nx < 0 {
                nx = w + nx;
            }

            if ny < 0 {
                ny = h + ny;
            }

            Point { x: nx, y: ny }
        })
        .collect()
}

fn safety_factor(robots: &Vec<Point>, w: i32, h: i32) -> i32 {
    let mut q1 = 0;
    let mut q2 = 0;
    let mut q3 = 0;
    let mut q4 = 0;

    let hw = w / 2;
    let hh = h / 2;

    for p in robots.iter() {
        if p.x < hw && p.y < hh {
            q1 += 1;
        } else if p.x < hw && p.y > hh {
            q2 += 1;
        } else if p.x > hw && p.y < hh {
            q3 += 1;
        } else if p.x > hw && p.y > hh {
            q4 += 1;
        }
    }

    q1 * q2 * q3 * q4
}

fn main() {
    let re = Regex::new(r"p=(?P<x>\d+),(?P<y>\d+) v=(?P<dx>\-?\d+),(?P<dy>\-?\d+)").unwrap();

    let robots: Vec<Robot> = read_to_string("input")
        .unwrap()
        .lines()
        .map(|line| {
            let c = re.captures(line).unwrap();
            Robot {
                position: Point {
                    x: c.name("x").unwrap().as_str().parse::<i32>().unwrap(),
                    y: c.name("y").unwrap().as_str().parse::<i32>().unwrap(),
                },
                velocity: Point {
                    x: c.name("dx").unwrap().as_str().parse::<i32>().unwrap(),
                    y: c.name("dy").unwrap().as_str().parse::<i32>().unwrap(),
                },
            }
        })
        .collect();

    let t = 200;
    let w = 101;
    let h = 103;

    let positions = solve(&robots, w, h, t);
    println!("Safety factor {}", safety_factor(&positions, w, h));
    println!();

    'time: for i in 1..8000 {
        let positions = solve(&robots, w, h, i);
        let mut set: HashSet<(i32, i32)> = HashSet::new();

        for p in positions.iter() {
            if set.contains(&(p.x, p.y)) {
                continue 'time;
            }

            set.insert((p.x, p.y));
        }

        println!("{}", i);

        for y in 0..h {
            let mut line: Vec<String> = Vec::new();

            for x in 0..w {
                let n = positions.iter().filter(|p| p.x == x && p.y == y).count();

                if n == 0 {
                    line.push(String::from("."));
                } else {
                    line.push(format!("{}", n));
                }
            }

            println!("{}", line.join(""));
        }
    }
}
