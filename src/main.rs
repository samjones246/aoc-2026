use std::{env, fs::File, io::Read};

use crate::{day1::Day1, day2::Day2, day3::Day3, day4::Day4, day5::Day5};

pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;

trait Solution {
    fn part1(&self, input: Vec<String>) -> String;
    fn part2(&self, input: Vec<String>) -> String;
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(day) = args.get(1).and_then(|s| s.parse::<i32>().ok()) else {
        eprintln!("usage: {} day", args[0]);
        return;
    };
    let solution: Box<dyn Solution> = match day {
        1 => Box::new(Day1::default()),
        2 => Box::new(Day2::default()),
        3 => Box::new(Day3::default()),
        4 => Box::new(Day4::default()),
        5 => Box::new(Day5::default()),
        _ => {
            eprintln!("day {day} not yet implemented");
            return;
        }
    };
    let Some(input) = read_input(&format!("input/{day}.txt")) else {
        eprintln!("missing input file: input/{day}.txt");
        return;
    };
    println!("p1 - {}", solution.part1(input.clone()));
    println!("p2 - {}", solution.part2(input.clone()));
}

fn read_input(path: &String) -> Option<Vec<String>> {
    let mut contents = String::new();
    File::open(path)
        .and_then(|mut f| f.read_to_string(&mut contents))
        .ok()?;
    let lines: Vec<String> = contents.split("\n").map(|s| s.to_string()).collect();
    Some(lines)
}
