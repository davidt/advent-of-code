use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;


fn n_paths(graph: &HashMap<&str, Vec<&str>>, source: &str, destination: &str) -> usize {
    match graph.get(source) {
        Some(next) => {
            if next.len() == 1 && next[0] == destination {
                return 1;
            } else {
                return next.iter()
                    .map(|n| n_paths(graph, *n, destination))
                    .sum();
            }
        },
        None => {
            return 0;
        },
    }
}


fn main() {
    let input = read_to_string("input").unwrap();

    let graph: HashMap<&str, Vec<&str>> = HashMap::from_iter(
        input.lines()
        .map(|line| {
            let (source, destinations) = line.split_once(": ").unwrap();

            (source, destinations.split(" ").collect())
        })
    );

    let part1 = n_paths(&graph, "you", "out");
    println!("Part 1: {}", part1);

    let mut parents: HashMap<&str, HashSet<&str>> = HashMap::new();
    for (parent, children) in graph.clone() {
        for child in children {
            parents.entry(child).or_default().insert(parent);
        }
    }

    let mut processed: HashSet<&str> = HashSet::new();
    let mut signal_counts: HashMap<&str, u128> = HashMap::new();
    let mut dac_counts: HashMap<&str, u128> = HashMap::new();
    let mut fft_counts: HashMap<&str, u128> = HashMap::new();
    let mut to_process: HashSet<&str> = HashSet::new();
    to_process.insert("svr");
    signal_counts.insert("svr", 1);
    dac_counts.insert("svr", 0);
    fft_counts.insert("svr", 0);

    loop {
        if to_process.is_empty() {
            break;
        }

        let mut next_layer: HashSet<&str> = HashSet::new();

        println!("to_process = {:?}", to_process);
        for node in to_process {
            if let Some(upstream) = parents.get(node) {
                if !upstream.is_subset(&processed) {
                    next_layer.insert(node);
                    continue;
                }
            }

            if processed.contains(node) {
                println!("ERROR: processed list already contains {}", node);
                continue;
            }

            let count = signal_counts.get(node).unwrap().clone();
            let dac_count = dac_counts.get(node).unwrap().clone();
            let fft_count = fft_counts.get(node).unwrap().clone();

            match graph.get(node) {
                Some(next) => {
                    for n in next {
                        *dac_counts.entry(n).or_insert(0) += dac_count;
                        *fft_counts.entry(n).or_insert(0) += fft_count;
                        *signal_counts.entry(n).or_insert(0) += count;

                        if node == "dac" {
                            *dac_counts.entry(n).or_insert(0) += fft_count;
                            println!("Setting dac_counts[{}] to {}", n, dac_counts[n]);
                        } else if node == "fft" {
                            *fft_counts.entry(n).or_insert(0) += count;
                            println!("Setting fft_counts[{}] to {}", n, fft_counts[n]);
                        }

                        next_layer.insert(n);
                    }
                },
                None => (),
            }

            processed.insert(node);
        }

        to_process = next_layer;
    }

    println!("signal_counts[fft] = {}", signal_counts["fft"]);
    println!("fft_counts[vbr] = {}", fft_counts["vbr"]);

    println!("Part 2: {}", dac_counts["out"]);
}
