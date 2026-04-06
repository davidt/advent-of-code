use std::fs::read_to_string;


#[derive(Debug)]
struct Map {
    grid: Vec<Vec<char>>,
    w: i32,
    h: i32,
}


type Position = (i32, i32);


impl Map {
    fn is_roll(&self, position: Position) -> bool {
        let (x, y) = position;
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return false;
        }

        let xi = usize::try_from(x).unwrap();
        let yi = usize::try_from(y).unwrap();

        return self.grid[yi][xi] == '@';
    }

    pub fn is_accessible(&self, position: Position) -> bool {
        let (x, y) = position;
        let mut surrounding = 0;

        if self.is_roll((x - 1, y - 1)) { surrounding += 1 }
        if self.is_roll((x, y - 1)) { surrounding += 1 }
        if self.is_roll((x + 1, y - 1)) { surrounding += 1 }
        if self.is_roll((x - 1, y)) { surrounding += 1 }
        if self.is_roll((x + 1, y)) { surrounding += 1 }
        if self.is_roll((x - 1, y + 1)) { surrounding += 1 }
        if self.is_roll((x, y + 1)) { surrounding += 1 }
        if self.is_roll((x + 1, y + 1)) { surrounding += 1 }

        return surrounding < 4;
    }

    pub fn get_rolls(&self) -> Vec<Position> {
        let mut result: Vec<Position> = Vec::new();

        for y in 0..self.h {
            for x in 0..self.w {
                if self.is_roll((x, y)) {
                    result.push((x, y));
                }
            }
        }

        return result;
    }

    pub fn n_accessible(&self) -> usize {
        let rolls = self.get_rolls();

        return rolls.iter()
            .filter(|p| self.is_accessible(**p))
            .count();
    }

    fn remove_step(&mut self, rolls: &Vec<Position>) -> (usize, Vec<Position>) {
        let (accessible, remaining): (Vec<_>, Vec<_>) = rolls.iter()
            .partition(|p| self.is_accessible(**p));

        let removed = accessible.iter()
            .map(|(x, y)| {
                let xi = usize::try_from(*x).unwrap();
                let yi = usize::try_from(*y).unwrap();
                self.grid[yi][xi] = 'x';
            })
            .count();

        return (removed, remaining);
    }

    pub fn access(&mut self) -> usize {
        let mut total_removed = 0_usize;
        let mut rolls = self.get_rolls();

        loop {
            let (removed, remaining) = self.remove_step(&rolls);

            if removed == 0 {
                break;
            }

            total_removed += removed;
            rolls = remaining;
        }

        return total_removed;
    }
}


fn main() {
    let grid: Vec<Vec<char>> = read_to_string("input")
        .unwrap()
        .lines()
        .map(|line| { return line.chars().collect::<Vec<char>>() })
        .collect();
    let mut map = Map {
        grid: grid.clone(),
        w: i32::try_from(grid[0].len()).unwrap(),
        h: i32::try_from(grid.len()).unwrap(),
    };

    println!("Part 1: {}", map.n_accessible());
    println!("Part 2: {}", map.access());
}
