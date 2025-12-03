use std::fs::read_to_string;


fn main() {
    let input = read_to_string("input").unwrap();

    let mut floor = 0;
    let mut i = 0;
    let mut position = -1;

    for c in input.chars() {
        i += 1;

        if c == '(' {
            floor += 1;
        } else {
            floor -= 1;
        }

        if position == -1 && floor == -1 {
            position = i;
        }
    }

    println!("Part 1: {}", floor);
    println!("Part 2: {}", position);
}
