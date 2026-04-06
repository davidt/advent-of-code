use std::fs::read_to_string;
use std::ops::Range;


fn main() {
    let input = read_to_string("input").unwrap();
    let (ranges_str, ingredients_str) = input.split_once("\n\n").unwrap();

    let mut ranges = ranges_str.lines()
        .map(|line| line.split("-").collect::<Vec<&str>>())
        .map(|parts| {
            let [start, end] = <[&str; 2]>::try_from(parts).ok().unwrap();

            start.parse::<u64>().unwrap()..(end.parse::<u64>().unwrap() + 1)
        })
        .collect::<Vec<Range<u64>>>();

    let ingredients = ingredients_str.lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect::<Vec<u64>>();

    let mut fresh = 0;

    for id in ingredients.into_iter() {
        for range in ranges.clone() {
            if range.contains(&id) {
                fresh += 1;
                break;
            }
        }
    }

    println!("Part 1: {}", fresh);

    ranges.sort_unstable_by_key(|k| (k.start, k.end));

    let mut new_ranges: Vec<Range<u64>> = Vec::new();
    let mut current_range = ranges[0].clone();

    for i in 1..ranges.len() {
        let range = &ranges[i];

        if &range.start < &current_range.end {
            if current_range.end < range.end {
                current_range.end = range.end;
            }
        } else {
            new_ranges.push(current_range);
            current_range = range.clone();
        }
    }

    new_ranges.push(current_range);

    let total_fresh: u64 = new_ranges.iter()
        .map(|range| range.end - range.start)
        .sum();

    println!("Part 2: {}", total_fresh);
}
