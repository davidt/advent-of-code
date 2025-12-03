use std::fs::read_to_string;


#[derive(Clone, Debug)]
struct Box {
    l: u32,
    w: u32,
    h: u32,
}


impl Box {
    pub fn wrapping_paper(&self) -> u32 {
        let a = self.l * self.w;
        let b = self.l * self.h;
        let c = self.w * self.h;

        let smallest = [a, b, c].into_iter().min().unwrap();

        return a * 2 + b * 2 + c * 2 + smallest;
    }

    pub fn ribbon(&self) -> u32 {
        let a = self.l + self.w;
        let b = self.l + self.h;
        let c = self.w + self.h;

        let smallest = [a, b, c].into_iter().min().unwrap();

        return (smallest * 2) + (self.l * self.w * self.h);
    }
}


fn main() {
    let input = read_to_string("input").unwrap();

    let boxes: Vec<Box> = input.lines()
        .map(|line| -> Box {
            let v: Vec<u32> = line.split('x')
                .map(|i| i.parse::<u32>().unwrap())
                .collect();

            return Box {
                l: v[0],
                w: v[1],
                h: v[2],
            };
        })
        .collect();

    let part1: u32 = boxes.iter()
        .map(|b| b.wrapping_paper())
        .sum();

    let part2: u32 = boxes.iter()
        .map(|b| b.ribbon())
        .sum();

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
