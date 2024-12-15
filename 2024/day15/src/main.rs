use std::fs::read_to_string;

#[derive(Clone)]
struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn advance(&self, instruction: &char) -> Option<Position> {
        match instruction {
            '^' => Some(Position {
                x: self.x,
                y: self.y - 1,
            }),
            '>' => Some(Position {
                x: self.x + 1,
                y: self.y,
            }),
            'v' => Some(Position {
                x: self.x,
                y: self.y + 1,
            }),
            '<' => Some(Position {
                x: self.x - 1,
                y: self.y,
            }),
            _ => None,
        }
    }
}

struct Map {
    data: Vec<Vec<char>>,
    w: usize,
    h: usize,
}

impl Map {
    pub fn print(&self) {
        for line in self.data.iter() {
            let chars: String = line.iter().collect();
            println!("{}", chars);
        }

        println!();
    }

    pub fn find_robot(&self) -> Option<Position> {
        for x in 0..self.w {
            for y in 0..self.h {
                if self.get(x, y) == '@' {
                    return Some(Position { x, y });
                }
            }
        }

        None
    }

    pub fn get(&self, x: usize, y: usize) -> char {
        self.data[y][x]
    }

    pub fn set(&mut self, position: &Position, value: char) {
        self.data[position.y][position.x] = value;
    }

    pub fn can_push(&self, position: &Position, instruction: &char) -> bool {
        let next = position.advance(instruction).unwrap();
        match self.get(next.x, next.y) {
            '.' => true,
            '#' => false,
            'O' => self.can_push(&next, instruction),
            '[' => {
                if *instruction == '^' || *instruction == 'v' {
                    let next1 = next.clone();
                    let next2 = Position {
                        x: next.x + 1,
                        y: next.y,
                    };
                    self.can_push(&next1, instruction) && self.can_push(&next2, instruction)
                } else {
                    self.can_push(&next, instruction)
                }
            }
            ']' => {
                if *instruction == '^' || *instruction == 'v' {
                    let next1 = next.clone();
                    let next2 = Position {
                        x: next.x - 1,
                        y: next.y,
                    };
                    self.can_push(&next1, instruction) && self.can_push(&next2, instruction)
                } else {
                    self.can_push(&next, instruction)
                }
            }
            _ => panic!(),
        }
    }

    pub fn push(&mut self, position: &Position, instruction: &char) {
        let next_pos = position.advance(instruction).unwrap();
        let current = self.get(position.x, position.y);
        println!("Push ({}, {}) {} {}", position.x, position.y, instruction, current);
        match self.get(next_pos.x, next_pos.y) {
            '.' => {
                self.set(&next_pos, current);
            }
            'O' => {
                self.push(&next_pos, instruction);
                self.set(&next_pos, current);
            }
            '[' => {
                if *instruction == '^' || *instruction == 'v' {
                    let next1 = next_pos.clone();
                    let next2 = Position {
                        x: next_pos.x + 1,
                        y: next_pos.y,
                    };
                    self.push(&next1, instruction);
                    self.push(&next2, instruction);
                } else {
                    self.push(&next_pos, instruction);
                }

                self.set(&next_pos, current);
            }
            ']' => {
                if *instruction == '^' || *instruction == 'v' {
                    let next1 = next_pos.clone();
                    let next2 = Position {
                        x: next_pos.x - 1,
                        y: next_pos.y,
                    };
                    self.push(&next1, instruction);
                    self.push(&next2, instruction);
                } else {
                    self.push(&next_pos, instruction);
                }
                self.set(&next_pos, current);
            }
            _ => panic!(),
        }
    }

    pub fn gps(&self) -> usize {
        let mut gps = 0;

        for y in 0..self.h {
            for x in 0..self.w {
                if self.get(x, y) == 'O' {
                    gps += (y * 100) + x;
                }
            }
        }

        gps
    }
}

fn simulate(map: &mut Map, instructions: &str) {
    map.print();

    let mut robot = map.find_robot().unwrap();

    for instruction in instructions.trim().chars() {
        let Some(next) = robot.advance(&instruction) else {
            continue;
        };
        let c = map.get(next.x, next.y);
        println!("{}", instruction);

        match c {
            '.' => {
                // Empty space, move the robot.
                map.set(&robot, '.');
                map.set(&next, '@');
                robot = next.clone();
            }
            '#' => {
                // Hit a wall, do nothing.
            }
            'O' => {
                if map.can_push(&robot, &instruction) {
                    map.push(&robot, &instruction);
                    map.set(&robot, '.');
                    robot = next.clone();
                }
            }
            '[' => {
                if map.can_push(&robot, &instruction) {
                    map.push(&robot, &instruction);
                    map.set(&robot, '.');
                    robot = next;
                }
            }
            ']' => {
                if map.can_push(&robot, &instruction) {
                    map.push(&robot, &instruction);
                    map.set(&robot, '.');
                    robot = next.clone();
                }
            }
            _ => panic!(),
        }

        map.print();
    }
}

fn main() {
    let input = read_to_string("sample3").unwrap();
    let (map_str, instructions) = input.split_once("\n\n").unwrap();

    let data1: Vec<Vec<char>> = map_str.lines().map(|line| line.chars().collect()).collect();

    let mut map1 = Map {
        data: data1.clone(),
        w: data1[0].len(),
        h: data1.len(),
    };

    simulate(&mut map1, instructions);
    map1.print();
    println!("Part 1 GPS: {}", map1.gps());
    println!();

    let data2: Vec<Vec<char>> = map_str
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => vec!['#', '#'],
                    'O' => vec!['[', ']'],
                    '.' => vec!['.', '.'],
                    '@' => vec!['@', '.'],
                    _ => panic!(),
                })
                .flatten()
                .collect()
        })
        .collect();

    let mut map2 = Map {
        data: data2.clone(),
        w: data2[0].len(),
        h: data2.len(),
    };

    simulate(&mut map2, instructions);
    map2.print();
}
