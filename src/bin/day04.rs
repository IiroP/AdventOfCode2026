use std::ops::Not;

use aoc2026::common::read_input;
use itertools::{Itertools, repeat_n};

const DAY: u32 = 4;

pub fn main() {
    let input = day_input();
    let part1_result = part1(&input);
    println!("Day {DAY}, part 1: {part1_result}");
    let part2_result = part2(&input);
    println!("Day {DAY}, part 2: {part2_result}");
}

// Parse input
fn process_input(input: Vec<String>) -> Vec<String> {
    input
}

// Parse sample input
fn _sample_input() -> Vec<String> {
    let data = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
    .split('\n')
    .map(|s| s.to_string())
    .collect();
    process_input(data)
}

// Parse day's input
fn day_input() -> Vec<String> {
    process_input(read_input(DAY))
}

fn part1(input: &Vec<String>) -> usize {
    input
        .iter()
        .filter_map(|a| {
            (1..a.len() + 1).find(|&n| {
                a.chars()
                    .chain(repeat_n('?', n))
                    .collect::<Vec<_>>()
                    .chunks(n)
                    // Remove last if it is short
                    .filter(|ch| ch.len() == n)
                    // Check if there exists a consistent pattern across all chunks
                    .fold(vec!['?'; n], |acc, ch| {
                        //println!("Comparing {:?} and {:?}", acc, ch);
                        acc.iter()
                            .zip(ch.iter())
                            .map(|(&a, &b)| {
                                if a == '#' || b == '?' {
                                    a
                                } else if a != b && a != '?' {
                                    // Invalid value encountered
                                    '#'
                                } else {
                                    b
                                }
                            })
                            .collect_vec()
                    })
                    .contains(&'#')
                    .not()
            })
        })
        .sum()
}

fn part2(input: &Vec<String>) -> usize {
    part1(&vec![input.join("")])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = _sample_input();
        assert_eq!(16, part1(&input));
        // Initially I missed this due to having max pattern length n-1
        let input2 = vec!["rorov".to_string()];
        assert_eq!(5, part1(&input2));
    }

    #[test]
    fn test_part2() {
        let input = vec![
            "rro??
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
"
            .replace('\n', ""),
        ];
        assert_eq!(16, part2(&input));
    }

    #[test]
    fn real_part1() {
        let input = day_input();
        assert_eq!(7984, part1(&input));
    }

    #[test]
    fn real_part2() {
        let input = day_input();
        assert_eq!(1999, part2(&input));
    }
}
