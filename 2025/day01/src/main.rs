use std::fs::read_to_string;


fn main() {
    let mut position = 50;
    let mut part1_count = 0;
    let mut part2_count = 0;

    for line in read_to_string("input").unwrap().lines() {
        let mut direction = String::from(line);
        let clicks = direction.split_off(1).parse::<i32>().unwrap();

        let full_rotations = clicks / 100;
        let partial_rotations = clicks % 100;

        let change = partial_rotations * (if direction == "L" { -1 } else { 1 });

        let new_position = (position + change).rem_euclid(100);

        // Add full rotations (100+ clicks)
        part2_count += full_rotations;

        // Moved past 0 on a partial rotation.
        if position != 0 && new_position != 0 {
            if (change > 0 && new_position < change) ||
               (change < 0 && new_position > 100 + change) {
                part2_count += 1;
            }
        }

        if new_position == 0 {
            // Finished at 0
            part1_count += 1;
            part2_count += 1;
        }

        position = new_position;
    }

    println!("Part 1 count: {}", part1_count);
    println!("Part 2 count: {}", part2_count);
}
