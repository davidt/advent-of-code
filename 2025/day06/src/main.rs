use std::iter::zip;
use std::fs::read_to_string;

use regex::Regex;


fn main() {
    let input = read_to_string("input").unwrap();
    let re = Regex::new(r"\s+").unwrap();

    let mut lines = input.lines().collect::<Vec<&str>>();
    let ops = re.split(lines.pop().unwrap()).collect::<Vec<&str>>();

    let operands = lines.iter()
        .map(|line|
            re.split(line.trim())
                .map(|n| n.parse::<u64>().unwrap())
                .collect::<Vec<u64>>()
        )
        .collect::<Vec<Vec<u64>>>();

    let mut part1 = 0;

    for i in 0..ops.len() {
        let data = operands.iter()
            .map(|line| line[i])
            .collect::<Vec<u64>>();

        part1 += match ops[i] {
            "*" => data.iter().fold(1, |acc, x| acc * x),
            "+" => data.iter().fold(0, |acc, x| acc + x),
            _ => panic!(),
        }
    }

    println!("Part 1: {}", part1);

    let mut new_operands: Vec<Vec<u64>> = Vec::new();
    let mut cur_operand: Vec<u64> = Vec::new();

    for ci in (0..lines[0].len()).rev() {
        let mut n = 0_u64;

        for i in 0..lines.len() {
            let c = &lines[i][ci..ci + 1];

            match c.parse::<u64>() {
                Ok(x) => n = n * 10 + x,
                Err(_) => continue,
            }
        }

        if n == 0 {
            new_operands.push(cur_operand);
            cur_operand = Vec::new();
        } else {
            cur_operand.push(n);
        }
    }

    new_operands.push(cur_operand);

    let mut part2 = 0;

    for (op, data) in zip(ops.iter().rev(), new_operands) {
        part2 += match *op {
            "*" => data.iter().fold(1, |acc, x| acc * x),
            "+" => data.iter().fold(0, |acc, x| acc + x),
            _ => panic!(),
        };
    }

    println!("Part 2: {}", part2);
}
