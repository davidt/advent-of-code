use itertools::Itertools;
use std::collections::VecDeque;
use std::fs::read_to_string;


fn remove_outer(s: &str) -> &str {
    &s[1..s.len() - 1]
}


#[derive(Debug)]
struct Machine {
    indicators: Vec<bool>,
    buttons: Vec<Vec<usize>>,
    joltages: Vec<u32>,
}


struct Matrix {
    cols: usize,
    data: Vec<i128>,
}


impl Machine {
    fn new(line: &str) -> Self {
        let mut parts: VecDeque<&str> = line.split_ascii_whitespace().collect();

        let indicators_str = parts.pop_front().unwrap();
        let indicators: Vec<bool> = remove_outer(indicators_str).chars()
            .map(|c| match c {
                '.' => false,
                '#' => true,
                _ => unreachable!(),
            })
            .collect();

        let joltages_str = parts.pop_back().unwrap();
        let joltages: Vec<u32> = remove_outer(joltages_str).split(',')
            .map(|j| j.parse::<u32>().unwrap())
            .collect();

        let buttons: Vec<Vec<usize>> = parts.iter()
            .map(|part| remove_outer(part)
                .split(',')
                .map(|i| i.parse::<usize>().unwrap())
                .collect::<Vec<usize>>()
            )
            .collect();

        Self {
            indicators,
            buttons,
            joltages,
        }
    }

    fn try_part1(&self, buttons: &Vec<usize>) -> bool {
        let mut lights = vec![false; self.indicators.len()];

        for i in buttons {
            for light in &self.buttons[*i] {
                lights[*light] = !lights[*light];
            }
        }

        return lights.iter().zip(self.indicators.iter())
            .all(|(a, b)| a == b);
    }

    fn part1(&self) -> usize {
        let n = self.buttons.len();

        for i in 0..n {
            let combinations = (0..n).combinations(i);

            for combination in combinations {
                if self.try_part1(&combination) {
                    return i;
                }
            }
        }

        panic!();
    }

    fn part2(&self) -> usize {
        let n_joltages = self.joltages.len();
        let n_buttons = self.buttons.len();

        let mut buttons_matrix = Matrix::new(n_joltages, n_buttons);

        for (i, indices) in self.buttons.iter().enumerate() {
            for &index in indices {
                if index < n_joltages {
                    buttons_matrix.set(index, i, 1);
                }
            }
        }

        let mut matrix = Matrix::new(n_joltages, n_buttons + 1);

        for i in 0..n_joltages {
            for j in 0..n_buttons {
                matrix.set(i, j, *buttons_matrix.get(i, j));
            }

            matrix.set(i, n_buttons, self.joltages[i] as i128);
        }

        let mut pivot_row = 0;
        let mut pivot_cols = Vec::with_capacity(n_joltages);
        let mut is_pivot_col = vec![false; n_buttons];

        for (c, is_pivot) in is_pivot_col.iter_mut().enumerate() {
            if pivot_row >= n_joltages {
                break;
            }

            let mut row = pivot_row;
            while row < n_joltages && *matrix.get(row, c) == 0 {
                row += 1;
            }

            if row < n_joltages {
                matrix.swap(pivot_row, row);
                let pivot_val = *matrix.get(pivot_row, c);

                for r in pivot_row + 1..n_joltages {
                    let val = *matrix.get(r, c);
                    if val != 0 {
                        let factor = val;
                        for k in c..=n_buttons {
                            let new_val = *matrix.get(r, k) * pivot_val - *matrix.get(pivot_row, k) * factor;
                            matrix.set(r, k, new_val);
                        }
                    }
                }

                pivot_cols.push(c);
                *is_pivot = true;
                pivot_row += 1;
            }
        }

        let free_vars: Vec<usize> = (0..n_buttons).filter(|&c| !is_pivot_col[c]).collect();
        let mut min_total: Option<usize> = None;
        let mut current_free_vals = vec![0i64; free_vars.len()];

        fn search(
            i: usize,
            free_vars: &Vec<usize>,
            free_vals: &mut Vec<i64>,
            matrix: &Matrix,
            pivot_cols: &[usize],
            num_buttons: usize,
            min_total: &mut Option<usize>,
        ) {
            if i == free_vars.len() {
                let mut valid = true;
                let mut x = vec![0i128; num_buttons];

                for (i, &fv) in free_vars.iter().enumerate() {
                    x[fv] = free_vals[i] as i128;
                }

                let n_pivots = pivot_cols.len();

                for r in (0..n_pivots).rev() {
                    let pc = pivot_cols[r];
                    let pivot_val = *matrix.get(r, pc);

                    let mut rhs = *matrix.get(r, num_buttons);
                    for k in pc + 1..num_buttons {
                        rhs -= *matrix.get(r, k) * x[k];
                    }

                    if rhs % pivot_val != 0 {
                        valid = false;
                        break;
                    }

                    let val = rhs / pivot_val;
                    if val < 0 {
                        valid = false;
                        break;
                    }
                    x[pc] = val;
                }

                if valid {
                    let sum: i128 = x.iter().sum();
                    if sum < i64::MAX as i128 {
                        let sum_usize = sum as usize;
                        if min_total.is_none_or(|m| sum_usize < m) {
                            *min_total = Some(sum_usize);
                        }
                    }
                }

                return;
            }

            let limit = if free_vars.len() > 1 { 200 } else { 20000 };
            for v in 0..=limit {
                free_vals[i] = v;
                search(
                    i + 1,
                    free_vars,
                    free_vals,
                    matrix,
                    pivot_cols,
                    num_buttons,
                    min_total,
                );
            }
        }

        search(
            0,
            &free_vars,
            &mut current_free_vals,
            &matrix,
            &pivot_cols,
            n_buttons,
            &mut min_total,
        );

        min_total.unwrap()
    }
}


impl Matrix {
    fn new(rows: usize, cols: usize) -> Self {
        Self {
            cols,
            data: vec![0; rows * cols],
        }
    }

    fn set(&mut self, row: usize, col: usize, value: i128) {
        self.data[row * self.cols + col] = value;
    }

    fn get(&self, row: usize, col: usize) -> &i128 {
        &self.data[row * self.cols + col]
    }

    fn swap(&mut self, r1: usize, r2: usize) {
        if r1 == r2 {
            return;
        }

        let cols = self.cols;
        for col in 0..cols {
            self.data.swap(r1 * cols + col, r2 * cols + col);
        }
    }

    fn print(&self) {
        for row in self.data.chunks(self.cols) {
            println!("{:?}", row);
        }

        println!();
    }
}


fn main() {
    let input = read_to_string("input").unwrap();

    let machines: Vec<Machine> = input.lines()
        .map(|line| Machine::new(line))
        .collect();

    let part1 = machines.iter()
        .map(|machine| machine.part1())
        .sum::<usize>();

    println!("Part 1: {}", part1);

    let part2 = machines.iter()
        .map(|machine| machine.part2())
        .sum::<usize>();

    println!("Part 2: {}", part2);
}
