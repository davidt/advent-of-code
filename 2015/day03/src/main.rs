use std::collections::HashSet;
use std::fs::read_to_string;


type Visited = HashSet<(i64, i64)>;


fn visit(houses: &mut Visited, instructions: impl Iterator<Item = char>) {
    let mut x = 0_i64;
    let mut y = 0_i64;

    for c in instructions {
        match c {
            '^' => {
                y += 1;
            },
            'v' => {
                y -= 1;
            },
            '<' => {
                x -= 1;
            },
            '>' => {
                x += 1;
            },
            _ => panic!(),
        }

        houses.insert((x, y));
    }
}


fn part1(instructions: &String) -> usize {
    let mut houses: Visited = HashSet::new();

    visit(&mut houses, instructions.chars().into_iter());

    return houses.len();
}


fn part2(instructions: &String) -> usize {
    let mut houses: Visited = HashSet::new();

    visit(&mut houses, instructions.chars().into_iter().step_by(2));
    visit(&mut houses, instructions.chars().into_iter().skip(1).step_by(2));

    return houses.len();
}


fn main() {
    let input = read_to_string("input").unwrap();

    let mut visited: Visited = HashSet::new();
    let mut x = 0_i64;
    let mut y = 0_i64;

    for c in input.chars() {
        match c {
            '^' => {
                y += 1;
            },
            'v' => {
                y -= 1;
            },
            '<' => {
                x -= 1;
            },
            '>' => {
                x += 1;
            },
            _ => panic!(),
        }

        visited.insert((x, y));
    }

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
