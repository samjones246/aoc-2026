use crate::Solution;

#[derive(Default)]
pub struct Day3;
impl Solution for Day3 {
    fn part1(&self, input: Vec<String>) -> String {
        let grid = parse_grid(input);

        let mut squares = 0;
        for r in 0..grid.len() {
            let row = &grid[r];
            for i in 0..row.len() {
                let col1 = row[i];
                for j in i + 1..row.len() {
                    let col2 = row[j];
                    let dist = col2 - col1;
                    if let Some(row2) = grid.get(r + dist)
                        && row2.contains(&col1)
                        && row2.contains(&col2)
                    {
                        squares += 1;
                    }
                }
            }
        }

        squares.to_string()
    }

    fn part2(&self, input: Vec<String>) -> String {
        let grid = parse_grid(input);

        let mut squares = 0;
        for r in 0..grid.len() {
            let row_tl = &grid[r];
            for c in 0..row_tl.len() {
                let top_left = row_tl[c];
                for rot in 0..=top_left.min(grid.len() - r - 1) {
                    let row_tr = &grid[r + rot];
                    for top_right in row_tr.iter().filter(|j| **j > top_left) {
                        let dist = top_right - top_left;
                        let bottom_left = (r + dist, top_left - rot);
                        let bottom_right = (r + dist + rot, top_left + dist - rot);
                        if let Some(row3) = grid.get(bottom_left.0)
                            && row3.contains(&bottom_left.1)
                            && let Some(row4) = grid.get(bottom_right.0)
                            && row4.contains(&bottom_right.1)
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares.to_string()
    }
}

fn parse_grid(input: Vec<String>) -> Vec<Vec<usize>> {
    input
        .iter()
        .map(|line| {
            line.char_indices()
                .filter(|(_, c)| *c == '#')
                .map(|(i, _)| i)
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;
    const EX1: &str = "
        #...#
        .....
        .....
        .....
        #...#
    "; // 1

    const EX2: &str = "
        .#..#
        .....
        .....
        .#..#
        .....
    "; // 1

    const EX3: &str = "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "; // 1

    const EX4: &str = "
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "; // 2

    const EX5: &str = "
        #####
        #####
        #####
        #####
        #####
    "; // 30

    const EX6: &str = "
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
    "; // 1

    const EX7: &str = "
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    "; // 6

    const EX8: &str = "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "; // 5

    const EX9: &str = "
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    "; // 196

    #[test]
    fn test_part_1() {
        test_example_p1(EX1, 1, "ex1");
        test_example_p1(EX2, 1, "ex2");
        test_example_p1(EX3, 1, "ex3");
        test_example_p1(EX4, 2, "ex4");
        test_example_p1(EX5, 30, "ex5");
    }

    #[test]
    fn test_part_2() {
        test_example_p2(EX6, 1, "ex6");
        test_example_p2(EX7, 6, "ex7");
        test_example_p2(EX8, 5, "ex8");
        test_example_p2(EX9, 196, "ex9");
    }

    fn test_example_p1(ex: &str, expected: i32, msg: &str) {
        let sol = Day3::default();
        let input = as_lines(ex);
        let result: i32 = sol.part1(input).parse().unwrap();
        assert_eq!(result, expected, "{msg}");
    }

    fn test_example_p2(ex: &str, expected: i32, msg: &str) {
        let sol = Day3::default();
        let input = as_lines(ex);
        let result: i32 = sol.part2(input).parse().unwrap();
        assert_eq!(result, expected, "{msg}");
    }

    fn as_lines(input: &str) -> Vec<String> {
        input
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect()
    }
}
