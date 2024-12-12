use std::collections::HashSet;
use std::fs::read_to_string;

type Map = Vec<Vec<char>>;
type Position = (i32, i32);
type Visited = HashSet<Position>;

#[derive(Debug)]
struct Plot {
    crop: char,
    edge_plots: Vec<Position>,
    perimeter: usize,
    visited: Visited,
}

fn get_crop(map: &Map, position: Position) -> char {
    let (x, y) = position;
    map[y as usize][x as usize]
}

fn walk(map: &Map, w: i32, h: i32, position: Position, plot: &mut Plot, visited: &mut Visited) {
    let (x, y) = position;

    if x < 0 || x >= w || y < 0 || y >= h || get_crop(map, position) != plot.crop {
        plot.perimeter += 1;
        plot.edge_plots.push(position);
        return;
    }

    if visited.contains(&position) {
        return;
    }

    visited.insert(position);
    plot.visited.insert(position);

    walk(map, w, h, (x, y - 1), plot, visited);
    walk(map, w, h, (x + 1, y), plot, visited);
    walk(map, w, h, (x, y + 1), plot, visited);
    walk(map, w, h, (x - 1, y), plot, visited);
}

fn is_adjacent(p1: &Position, p2: &Position, dx: i32, dy: i32) -> bool {
    let (x1, y1) = p1;
    let (x2, y2) = p2;

    (x2 - x1) == dx && (y2 - y1) == dy
}

fn take_adjacent(edge_plots: &mut Vec<Position>, p1: &Position, dx: i32, dy: i32) -> Option<Position> {
    for i in 0..edge_plots.len() {
        let p2 = edge_plots[i];

        if is_adjacent(p1, &p2, dx, dy) {
            edge_plots.remove(i);
            return Some(p2);
        }
    }

    None
}

fn count_edges(plot: &Plot) -> usize {
    let mut edge_plots: Vec<Position> = plot.edge_plots.clone();
    let mut edges: usize = 0;

    loop {
        if edge_plots.is_empty() {
            break;
        }

        let start = edge_plots.pop().unwrap();

        let mut left = take_adjacent(&mut edge_plots, &start, -1, 0);
        let mut right = take_adjacent(&mut edge_plots, &start, 1, 0);
        if left.is_some() || right.is_some() {
            loop {
                match left {
                    Some(l) => left = take_adjacent(&mut edge_plots, &l, -1, 0),
                    None => break,
                }
            }

            loop {
                match right {
                    Some(r) => right = take_adjacent(&mut edge_plots, &r, 1, 0),
                    None => break,
                }
            }
        } else {
            let mut up = take_adjacent(&mut edge_plots, &start, 0, -1);
            loop {
                match up {
                    Some(u) => up = take_adjacent(&mut edge_plots, &u, 0, -1),
                    None => break,
                }
            }

            let mut down = take_adjacent(&mut edge_plots, &start, 0, 1);
            loop {
                match down {
                    Some(d) => down = take_adjacent(&mut edge_plots, &d, 0, 1),
                    None => break,
                }
            }
        }

        edges += 1
    }

    edges
}

fn main() {
    let map: Map = read_to_string("input")
        .unwrap()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    for line in map.iter() {
        let s: String = line.iter().collect();
        println!("{}", s);
    }
    println!();

    let h = map.len() as i32;
    let w = map[0].len() as i32;

    let mut visited: Visited = HashSet::new();
    let mut plots: Vec<Plot> = Vec::new();

    for y in 0..h {
        for x in 0..w {
            let position = (x, y);

            if visited.contains(&(x, y)) {
                continue;
            }

            let mut plot = Plot {
                crop: get_crop(&map, position),
                edge_plots: Vec::new(),
                perimeter: 0,
                visited: HashSet::new(),
            };

            walk(&map, w, h, position, &mut plot, &mut visited);

            plots.push(plot);
        }
    }

    let price: usize = plots
        .iter()
        .map(|plot| plot.visited.len() * plot.perimeter)
        .sum();

    println!("Total fence price without discount: {}", price);

    let discounted: usize = plots
        .iter()
        .map(|plot| plot.visited.len() * count_edges(plot))
        .sum();

    println!("Total fence price with discount: {}", discounted);
}
