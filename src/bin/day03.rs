use aoc2026::common::read_input;

const DAY: u32 = 3;

pub fn main() {
    let input = day_input();
    let part1_result = part1(&input);
    println!("Day {DAY}, part 1: {part1_result}");
    let part2_result = part2(&input);
    println!("Day {DAY}, part 2: {part2_result}");
}

// Parse input
fn process_input(input: Vec<String>) -> Vec<(i64, i64)> {
    input
        .iter()
        .enumerate()
        .flat_map(|(a, row)| {
            row.chars().enumerate().filter_map(move |(b, symbol)| {
                if symbol == '#' {
                    Some((a as i64, b as i64))
                } else {
                    None
                }
            })
        })
        .collect()
}

// Parse sample input
fn _sample_input(input: &str) -> Vec<(i64, i64)> {
    let data = input.split('\n').map(|s| s.to_string()).collect();
    process_input(data)
}

// Parse day's input
fn day_input() -> Vec<(i64, i64)> {
    process_input(read_input(DAY))
}

fn part1(input: &Vec<(i64, i64)>) -> usize {
    input
        .iter()
        .flat_map(|(a, b)| {
            input.iter().filter_map(move |(c, d)| {
                let ad = (*a, *d);
                let cb = (*c, *b);
                if a <= c || b <= d || a - c != b - d {
                    None
                } else if input.contains(&ad) && input.contains(&cb) {
                    Some(ad)
                } else {
                    None
                }
            })
        })
        .count()
}

// Idea: select two points (one edge from (a,b) to (c,d)) and check if the other two points of the square exist
fn part2(input: &Vec<(i64, i64)>) -> usize {
    input
        .iter()
        .flat_map(|(a, b)| {
            input.iter().filter_map(move |(c, d)| {
                if a > c || b >= d || (a == c && b == d) {
                    return None;
                }
                let y_diff = c - a;
                let x_diff = d - b;
                let ad = (*a + x_diff, *b - y_diff);
                let cb = (*c + x_diff, *d - y_diff);
                if ad.0 < 0 || ad.1 < 0 || cb.0 < 0 || cb.1 < 0 {
                    return None;
                }
                if input.contains(&ad) && input.contains(&cb) {
                    Some(1)
                } else {
                    None
                }
            })
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = _sample_input(
            "#...#
.....
.....
.....
#...#",
        );
        let input1 = _sample_input(
            ".#..#
.....
.....
.#..#
.....",
        );
        let input2 = _sample_input(
            ".....
.....
.##..
.##..
.....
",
        );
        let input3 = _sample_input(
            "#.###
.##.#
##.##
.#.#.
.##.#
",
        );
        let input4 = _sample_input(
            "#####
#####
#####
#####
#####
",
        );
        assert_eq!(1, part1(&input));
        assert_eq!(1, part1(&input1));
        assert_eq!(1, part1(&input2));
        assert_eq!(1, part1(&input3));
        assert_eq!(30, part1(&input4));
    }

    #[test]
    fn test_part2() {
        let input = _sample_input(
            "#...#
.....
.....
.....
#...#
",
        );
        let input1 = _sample_input(
            ".#...
....#
.....
#....
...#.
",
        );
        let input2 = _sample_input(
            "..#..
.....
#...#
.....
..#..
",
        );
        let input3 = _sample_input(
            "....#..
.......
#......
.......
......#
.......
..#....
",
        );
        let input4 = _sample_input(
            "#.###
.##.#
##.##
.#.#.
.##.#
",
        );
        let input5 = _sample_input(
            "#######
#######
#######
#######
#######
#######
#######
",
        );
        assert_eq!(1, part2(&input));
        assert_eq!(1, part2(&input1));
        assert_eq!(1, part2(&input2));
        assert_eq!(1, part2(&input3));
        assert_eq!(5, part2(&input4));
        assert_eq!(196, part2(&input5));
    }

    #[test]
    fn real_part1() {
        let input = day_input();
        assert_eq!(361, part1(&input));
    }

    #[test]
    fn real_part2() {
        let input = day_input();
        assert_eq!(1880, part2(&input));
    }
}
