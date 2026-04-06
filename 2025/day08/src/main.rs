use std::collections::HashSet;
use std::fs::read_to_string;


type JunctionBox = (i64, i64, i64);
type Circuit = HashSet<usize>;

struct Circuits {
    data: Vec<Circuit>,
}


fn distance(a: &JunctionBox, b: &JunctionBox) -> i64 {
    let dx = (a.0 - b.0).abs();
    let dy = (a.1 - b.1).abs();
    let dz = (a.2 - b.2).abs();
    let dxy = (dx * dx + dy * dy).isqrt();

    (dxy * dxy + dz * dz).isqrt()
}


impl Circuits {
    fn new(n: usize) -> Self {
        Self {
            data: (0..n).into_iter()
                .map(|i| HashSet::from([i]))
                .collect(),
        }
    }

    fn merge(&mut self, a: &usize, b: &usize) {
        let (to_merge, mut remainder): (Vec<_>, Vec<_>) = self.data.iter().partition(
            |d| d.contains(a) || d.contains(b));

        if remainder.len() == 0 {
            println!("{:?} {:?}", a, b);
        }

        if to_merge.len() == 2 {
            let a = to_merge[0].clone();
            let b = to_merge[1].clone();

            let n: Circuit = a.union(&b).cloned().collect();
            remainder.push(&n);
            self.data = remainder.into_iter().cloned().collect();
        }
    }
}


fn main() {
    let input = read_to_string("input").unwrap();
    let boxes: Vec<JunctionBox> = input.lines()
        .map(|line| {
            let parts: Vec<&str> = line.split(",").collect();

            (
                parts[0].parse::<i64>().unwrap(),
                parts[1].parse::<i64>().unwrap(),
                parts[2].parse::<i64>().unwrap(),
            )
        })
        .collect();

    let n = boxes.len();
    let mut closest: Vec<(usize, usize, i64)> = Vec::with_capacity(n * n);

    for i in 0..n-1 {
        for j in i..n {
            if i == j {
                continue;
            }

            closest.push((i, j, distance(&boxes[i], &boxes[j])));
        }
    }

    closest.sort_by_key(|i| i.2);

    let mut circuits = Circuits::new(n);

    for i in 0..closest.len() {
        if circuits.data.len() == 1 {
            break;
        }

        if i == 1000 {
            circuits.data.sort_by_key(|d| d.len());
            let counts = circuits.data.iter()
                .rev()
                .map(|c| c.len())
                .collect::<Vec<usize>>();

            println!("Part 1: {}", counts[0] * counts[1] * counts[2]);
        }

        let neighbors = closest[i];

        let (to_merge, mut remainder): (Vec<_>, Vec<_>) = circuits.data.iter().partition(
            |d| d.contains(&neighbors.0) || d.contains(&neighbors.1));

        if remainder.len() == 0 {
            let a = boxes[neighbors.0];
            let b = boxes[neighbors.1];
            println!("Part 2: {}", a.0 * b.0);
        }

        if to_merge.len() == 2 {
            let a = to_merge[0].clone();
            let b = to_merge[1].clone();
            let n: Circuit = a.union(&b).cloned().collect();
            remainder.push(&n);
            circuits.data = remainder.into_iter().cloned().collect();
        }
    }
}
