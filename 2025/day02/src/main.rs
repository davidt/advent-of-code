use std::fs::read_to_string;


fn digits(num: i64) -> u32 {
    return (num.ilog10() + 1).into();
}


fn main() {
    let input = read_to_string("input").unwrap();

    let ranges: Vec<(i64, i64)> = input
        .trim_end()
        .split(',')
        .map(|range| {
            let (a, b) = range.split_once('-').unwrap();
            (a.parse::<i64>().unwrap(), b.parse::<i64>().unwrap())
        })
        .collect();

    let part1_result: i64 = ranges.iter()
        .map(|(low, high)| -> i64 {
            return (*low..=*high)
                .map(|id| -> i64 {
                    let id_s = id.to_string();
                    let l = id_s.len();

                    if l % 2 != 0 {
                        return 0;
                    }

                    let (a, b) = id_s.split_at(l / 2);

                    if a == b {
                        return id;
                    } else {
                        return 0;
                    }
                })
                .sum();
        })
        .sum();

    let part2_result: i64 = ranges.iter()
        .map(|(low, high)| -> i64 {
            return (*low..=*high)
                .map(|id| -> i64 {
                    let d = digits(id);

                    for r in (1..=(d / 2)).rev() {
                        if d % r > 0 {
                            continue;
                        }

                        let reps = usize::try_from(d / r).unwrap();

                        if id.to_string() == (id % 10_i64.pow(r)).to_string().repeat(reps) {
                            return id;
                        }
                    }

                    return 0;
                })
                .sum();
        })
        .sum();

    println!("Part 1: {}", part1_result);
    println!("Part 2: {}", part2_result);
}
