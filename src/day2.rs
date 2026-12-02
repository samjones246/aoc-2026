use std::collections::HashMap;

use crate::Solution;

#[derive(Default)]
pub struct Day2;
impl Solution for Day2 {
    fn part1(&self, input: Vec<String>) -> String {
        let prog: Vec<i32> = input[0]
            .chars()
            .map(|c| match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("not a waypoint"),
            })
            .collect();

        let mut pos = 0;
        let mut len = 0;
        for ins in prog {
            let target = if ins <= pos { ins + 6 } else { ins };
            len += target - pos;
            pos = target % 6;
        }
        len.to_string()
    }

    fn part2(&self, input: Vec<String>) -> String {
        let mut instrs: HashMap<i32, i32> = HashMap::new();
        for c in input[0].chars() {
            let k = match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("not a waypoint"),
            };
            *instrs.entry(k).or_default() += 1;
        }
        let mut pos = 0;
        let mut len = 0;
        for _ in 0..input[0].len() {
            for dest in (pos + 1..=pos + 6).rev() {
                let instr = dest % 6;
                let stock = instrs.entry(instr).or_default();
                if *stock > 0 {
                    let dist = dest - pos;
                    len += dist;
                    pos = instr;
                    *stock -= 1;
                    break;
                }
            }
        }
        len.to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_1_ex_1() {
        test_part_1_for_input("obbvb", 16);
    }

    #[test]
    fn test_part_1_ex_2() {
        test_part_1_for_input("roygbv", 11);
    }

    #[test]
    fn test_part_1_ex_3() {
        test_part_1_for_input("vbgyor", 30);
    }

    #[test]
    fn test_part_1_ex_4() {
        test_part_1_for_input("vvvvvv", 35);
    }

    #[test]
    fn test_part_2_ex_1() {
        test_part_2_for_input("rybryb", 32);
    }

    #[test]
    fn test_part_2_ex_2() {
        test_part_2_for_input("vrvbvg", 33);
    }

    #[test]
    fn test_part_2_ex_3() {
        test_part_2_for_input("groovyyoyo", 55);
    }

    #[test]
    fn test_part_2_ex_4() {
        test_part_2_for_input("roygbvroygbvroygbv", 103);
    }

    fn test_part_1_for_input(input: &str, expected: i32) {
        let sol = Day2::default();
        let input = vec![String::from(input)];
        let result: i32 = sol.part1(input).parse().unwrap();
        assert_eq!(result, expected);
    }
    fn test_part_2_for_input(input: &str, expected: i32) {
        let sol = Day2::default();
        let input = vec![String::from(input)];
        let result: i32 = sol.part2(input).parse().unwrap();
        assert_eq!(result, expected);
    }
}
