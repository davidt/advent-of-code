use std::fs::read_to_string;


fn max_in_range(bank: &Vec<u64>, start: usize, end: usize) -> usize {
    let mut max: u64 = 0;
    let mut max_i: usize = 0;

    for i in start..end {
        if bank[i] > max {
            max = bank[i];
            max_i = i;
        }
    }

    return max_i;
}


fn get_max_joltage(bank: &Vec<u64>, activated: usize) -> u64 {
    let n = bank.len();

    let mut max_indices = vec![0; activated];
    let mut base: usize = 0;

    for i in 0..activated {
        let max_i = max_in_range(bank, base, n - activated + i + 1);
        max_indices[i] = max_i;
        base = max_i + 1;
    }

    let mut result = 0;

    for index in max_indices.iter() {
        result = result * 10 + bank[*index];
    }

    return result;
}


fn main() {
    let input = read_to_string("input").unwrap();
    let banks: Vec<Vec<u64>> = input.lines()
        .map(|line| line.chars()
            .map(|c| c.to_string().parse::<u64>().unwrap())
            .collect()
        )
        .collect();

    let part1_joltage: u64 = banks.iter()
        .map(|bank| get_max_joltage(bank, 2))
        .sum();

    let part2_joltage: u64 = banks.iter()
        .map(|bank| get_max_joltage(bank, 12))
        .sum();

    println!("Part 1: {}", part1_joltage);
    println!("Part 2: {}", part2_joltage);
}
