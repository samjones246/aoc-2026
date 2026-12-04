use crate::Solution;

#[derive(Default)]
pub struct Day4;
impl Solution for Day4 {
    fn part1(&self, input: Vec<String>) -> String {
        let mut count = 0;
        for line in input {
            count += pattern_size(&line);
        }
        count.to_string()
    }

    fn part2(&self, input: Vec<String>) -> String {
        let line: String = input.iter().flat_map(|s| s.chars()).collect();
        pattern_size(&line).to_string()
    }
}

fn pattern_size(line: &String) -> usize {
    let chars: Vec<char> = line.chars().collect();
    for len in 1..=line.len() {
        let mut pattern: Vec<Option<char>> = vec![None; len];
        let mut fit = true;
        for i in 0..line.len() {
            let i_p = i % len;
            match chars[i] {
                '?' => continue,
                c if pattern[i_p] == Some(c) => continue,
                c if pattern[i_p].is_none() => pattern[i_p] = Some(c),
                _ => {
                    fit = false;
                    break;
                }
            }
        }
        if fit {
            return len;
        }
    }
    panic!("no pattern found for {line}");
}

#[cfg(test)]
mod test {
    use super::*;

    const EX1: &str = "
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "; // 16

    const EX2: &str = "
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "; // 16

    #[test]
    fn test_part_1() {
        let sol = Day4::default();
        let input = as_lines(EX1);
        let result: i32 = sol.part1(input).parse().unwrap();
        assert_eq!(result, 16);
    }

    #[test]
    fn test_part_2() {
        let sol = Day4::default();
        let input = as_lines(EX2);
        let result: i32 = sol.part2(input).parse().unwrap();
        assert_eq!(result, 16);
    }

    fn as_lines(input: &str) -> Vec<String> {
        input
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect()
    }
}
