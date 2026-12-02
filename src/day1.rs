use std::collections::HashMap;

use crate::Solution;

#[derive(Default)]
pub struct Day1;

impl Solution for Day1 {
    fn part1(&self, input: Vec<String>) -> String {
        let ids = parse(input);
        let mut ids = sort_by_count(ids);
        ids.reverse();
        let result = ids
            .iter()
            .take(3)
            .map(|n| *n)
            .reduce(|acc, n| acc * n)
            .expect("reduce ids list");
        format!("{result}")
    }
    fn part2(&self, input: Vec<String>) -> String {
        let ids = parse(input);
        let ids = sort_by_count(ids);
        let result = ids
            .iter()
            .take(3)
            .map(|n| *n)
            .reduce(|acc, n| acc * n)
            .expect("reduce ids list");
        format!("{result}")
    }
}

fn parse(input: Vec<String>) -> Vec<i32> {
    input
        .iter()
        .map(|s| s.parse().expect("parse int"))
        .collect()
}

fn sort_by_count(ids: Vec<i32>) -> Vec<i32> {
    let mut freq: HashMap<i32, i32> = HashMap::new();

    for id in &ids {
        *freq.entry(*id).or_insert(0) += 1
    }
    let mut ids: Vec<i32> = freq.keys().map(|n| *n).collect();
    ids.sort_by(|a, b| freq[a].cmp(&freq[b]));
    ids
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_1() {
        let sol = Day1::default();
        let input: Vec<String> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
        .iter()
        .map(|d| d.to_string())
        .collect();
        let result = sol.part1(input);
        assert_eq!(result, "186276")
    }

    #[test]
    fn test_part_2() {
        let sol = Day1::default();
        let input: Vec<String> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
        .iter()
        .map(|d| d.to_string())
        .collect();
        let result = sol.part2(input);
        assert_eq!(result, "193050")
    }
}
