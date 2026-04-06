use std::iter::zip;
use std::fs::read_to_string;


fn main() {
    let input = read_to_string("input").unwrap();
    let mut parts: Vec<&str> = input.split("\n\n").collect();

    let trees: Vec<(u32, u32, Vec<u32>)> = parts.pop().unwrap().lines()
        .map(|line| {
            let (dims, counts_str) = line.split_once(": ").unwrap();
            let (w_str, h_str) = dims.split_once("x").unwrap();
            let counts: Vec<u32> = counts_str.split(" ")
                .map(|i| i.parse::<u32>().unwrap())
                .collect();

            (
                w_str.parse::<u32>().unwrap(),
                h_str.parse::<u32>().unwrap(),
                counts,
            )
        })
        .collect();

    let gifts: Vec<u32> = parts.iter()
        .map(|part| part.chars().filter(|c| *c == '#').count() as u32)
        .collect();

    let mut total = 0;

    for (w, h, counts) in trees {
        let tree_area = w * h;
        let gift_area = zip(counts, gifts.iter())
            .map(|(c, g)| c * g)
            .sum();

        if tree_area > gift_area {
            total += 1;
        }
    }

    println!("{}", total);
}
