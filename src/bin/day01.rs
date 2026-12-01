use std::collections::HashMap;

use aoc2026::common::read_input;
use itertools::Itertools;

const DAY: u32 = 1;

pub fn main() {
    let input = day_input();
    let part1_result = part1(&input);
    println!("Day {DAY}, part 1: {part1_result}");
    let part2_result = part2(&input);
    println!("Day {DAY}, part 2: {part2_result}");
}

// Parse input
fn process_input(input: Vec<String>) -> Vec<i64> {
    input
        .into_iter()
        .map(|s| s.parse::<i64>().unwrap())
        .collect()
}

// Parse sample input
fn _sample_input() -> Vec<i64> {
    let data = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
    .split('\n')
    .map(|s| s.to_string())
    .collect();
    process_input(data)
}

// Parse day's input
fn day_input() -> Vec<i64> {
    process_input(read_input(DAY))
}

fn part1(input: &Vec<i64>) -> i64 {
    input
        .into_iter()
        .fold(HashMap::new(), |mut counts, num| {
            *counts.entry(*num).or_insert(0) += 1;
            counts
        })
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .rev()
        .take(3)
        .map(|(num, _)| num)
        .product()
}

fn part2(input: &Vec<i64>) -> i64 {
    input
        .into_iter()
        .fold(HashMap::new(), |mut counts, num| {
            *counts.entry(*num).or_insert(0) += 1;
            counts
        })
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .take(3)
        .map(|(num, _)| num)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = _sample_input();
        assert_eq!(186276, part1(&input));
    }

    #[test]
    fn test_part2() {
        let input = _sample_input();
        assert_eq!(193050, part2(&input));
    }

    #[test]
    fn real_part1() {
        let input = day_input();
        assert_eq!(50516100, part1(&input));
    }

    #[test]
    fn real_part2() {
        let input = day_input();
        assert_eq!(65444400, part2(&input));
    }
}
