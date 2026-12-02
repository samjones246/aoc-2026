use std::{
    env,
    fs::File,
    io::{self, Read},
};

use crate::{day1::Day1, day2::Day2};

pub mod day1;
pub mod day2;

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
        _ => panic!("not yet implemented"),
    };
    let input = read_input(&format!("input/{day}.txt")).expect("read real input");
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
