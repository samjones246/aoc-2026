use std::{
    collections::{HashMap, HashSet},
    fmt::Debug,
    iter::{self, empty},
};

use itertools::{Itertools, repeat_n};

use crate::Solution;

#[derive(Default)]
pub struct Day5;
impl Solution for Day5 {
    fn part1(&self, input: Vec<String>) -> String {
        let instrs = parse(&input[0]);
        let result = (0..=3)
            .flat_map(|k| repeat_n(instrs.clone(), k).multi_cartesian_product())
            .map(|prog| (prog.clone(), TimerValue::new().run(prog).value))
            .unique_by(|(_, v)| *v)
            .sorted_by(|(_, v1), (_, v2)| v1.cmp(v2))
            .map(|(_, v)| v)
            .sum::<i32>();

        result.to_string()
    }

    fn part2(&self, input: Vec<String>) -> String {
        let instrs = parse(&input[0]);
        sum_distinct_results(instrs).to_string()
    }
}

#[derive(Clone, Copy)]
enum Instruction {
    Push(i32),
    Mult(i32),
    Div(i32),
    Replace(i32, i32),
    Oct,
    Pop,
}

impl Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Self::Push(a) => format!("[{a}]"),
            Self::Mult(a) => format!("[*{a}]"),
            Self::Div(a) => format!("[/{a}]"),
            Self::Replace(a, b) => format!("[{a}->{b}]"),
            Self::Oct => format!("[oct]"),
            Self::Pop => format!("[bksp]"),
        };
        write!(f, "{str}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TimerValue {
    value: i32,
}

impl TimerValue {
    fn new() -> Self {
        Self { value: 0 }
    }
    fn from(value: i32) -> Self {
        Self { value }
    }
    fn apply(&self, inst: Instruction) -> Self {
        match inst {
            Instruction::Push(a) => match a {
                0 => Self::from(a),
                _ => Self::from(format!("{}{}", self.value, a).parse().unwrap()),
            },
            Instruction::Mult(a) => Self::from(self.value * a),
            Instruction::Div(a) => Self::from(self.value / a),
            Instruction::Replace(a, b) => Self::from(
                self.value
                    .to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse()
                    .unwrap(),
            ),
            Instruction::Oct => Self::from(format!("{:o}", self.value).parse().unwrap()),
            Instruction::Pop => match self.value {
                0 => self.clone(),
                _ if self.value < 10 => Self::new(),
                _ => {
                    let self_str = self.value.to_string();
                    let self_str = &self_str[0..self_str.len() - 1];

                    Self::from(self_str.parse().unwrap())
                }
            },
        }
    }
    fn run(&self, prog: Vec<Instruction>) -> Self {
        let result = prog
            .iter()
            .fold(*self, |val: TimerValue, inst: &Instruction| {
                val.apply(*inst)
            });

        // println!("{prog:?}: {}", result.value);
        result
    }
}

fn parse(line: &String) -> Vec<Instruction> {
    line.split(" ")
        .map(|s| &s[1..s.len() - 1])
        .map(|s| match s {
            "bksp" => Instruction::Pop,
            "oct" => Instruction::Oct,
            _ if s.starts_with("*") => Instruction::Mult(s[1..s.len()].parse().unwrap()),
            _ if s.starts_with("/") => Instruction::Div(s[1..s.len()].parse().unwrap()),
            _ if s.contains("->") => {
                let vals: Vec<i32> = s.split("->").map(|s| s.parse().unwrap()).collect();
                Instruction::Replace(vals[0], vals[1])
            }
            _ => Instruction::Push(s.parse().unwrap()),
        })
        .collect()
}

fn sum_distinct_results(instructions: Vec<Instruction>) -> i32 {
    let mut results: HashSet<i32> = HashSet::new();
    let mut next = vec![TimerValue::new()];
    while !next.is_empty() {
        let val = next.pop().unwrap();
        results.insert(val.value);
        for inst in &instructions {
            let res = val.apply(*inst);
            if res.value < 10000 && !results.contains(&res.value) {
                next.push(res);
            }
        }
    }
    results.iter().sum()
}

#[cfg(test)]
mod test {
    use super::*;

    const EX1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]"; // 4268

    #[test]
    fn test_part_1() {
        let sol = Day5::default();
        let input = vec![EX1.to_string()];
        let result: i32 = sol.part1(input).parse().unwrap();
        assert_eq!(result, 4268);
    }

    #[test]
    fn test_part_2() {
        let sol = Day5::default();
        let input = vec![EX1.to_string()];
        let result: i32 = sol.part2(input).parse().unwrap();
        assert_eq!(result, 35332647);
    }
}
