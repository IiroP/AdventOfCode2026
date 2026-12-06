use std::collections::HashSet;

use aoc2026::common::read_input;
use itertools::Itertools;
use regex::Regex;

const DAY: u32 = 5;

pub fn main() {
    let input = day_input();
    let part1_result = part1(&input);
    println!("Day {DAY}, part 1: {part1_result}");
    let part2_result = part2(&input);
    println!("Day {DAY}, part 2: {part2_result}");
}

// Parse input
fn process_input(input: Vec<String>) -> Vec<String> {
    input[0]
        .replace("[", "")
        .replace("]", "")
        .split(" ")
        .map(|s| s.to_string())
        .collect()
}

// Parse sample input
fn _sample_input() -> Vec<String> {
    let data = vec!["[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()];
    process_input(data)
}

// Parse day's input
fn day_input() -> Vec<String> {
    process_input(read_input(DAY))
}

fn press(key: &str, value: &str) -> String {
    let regex_multiply = Regex::new(r"\*(\d)").unwrap();
    let regex_div = Regex::new(r"\/(\d)").unwrap();
    let regex_replace = Regex::new(r"(\d)->(\d)").unwrap();
    let result = if key == "bksp" {
        if value.len() > 1 {
            value[..value.len() - 1].to_string()
        } else {
            "0".to_string()
        }
    } else if key == "oct" {
        format!("{:o}", value.parse::<u64>().unwrap())
    } else if let Some(cap) = regex_multiply.captures(key) {
        format!(
            "{}",
            value.parse::<u64>().unwrap() * cap[1].parse::<u64>().unwrap()
        )
    } else if let Some(cap) = regex_div.captures(key) {
        format!(
            "{}",
            value.parse::<u64>().unwrap() / cap[1].parse::<u64>().unwrap()
        )
    } else if let Some(cap) = regex_replace.captures(key) {
        value.replace(&cap[1], &cap[2])
    } else {
        if value == "0" {
            key.to_string()
        } else {
            format!("{}{}", value, key)
        }
    };

    if result.len() > 4 {
        value.to_string()
    } else {
        result
    }
}

fn part1(input: &Vec<String>) -> u64 {
    (1..=3)
        .flat_map(|n| {
            (1..=n)
                .map(|_| input.iter())
                .multi_cartesian_product()
                .map(|pr| pr.iter().fold("0".to_string(), |acc, &k| press(k, &acc)))
        })
        .unique()
        .filter_map(|value| value.parse::<u64>().ok())
        .sum()
}

// Slow but works (25s in releae mode)
fn part2(input: &Vec<String>) -> u64 {
    let mut checked = HashSet::new();
    let mut queue = input.iter().map(|a| (a, "0".to_string())).collect_vec();
    while !queue.is_empty() {
        let state = queue.pop().unwrap();
        if checked.contains(&state) {
            continue;
        }
        checked.insert(state.clone());
        let next = press(state.0, &state.1);
        if next != state.1 {
            // If value changed, add next states
            input.iter().for_each(|k| queue.push((k, next.clone())));
        }
    }
    checked
        .iter()
        .map(|state| state.clone().1)
        .unique()
        .filter_map(|value| value.parse::<u64>().ok())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = _sample_input();
        assert_eq!(4268, part1(&input));
    }

    #[test]
    fn test_part2() {
        let input = _sample_input();
        assert_eq!(35332647, part2(&input));
    }

    #[test]
    fn real_part1() {
        let input = day_input();
        assert_eq!(16122, part1(&input));
    }

    #[test]
    fn real_part2() {
        let input = day_input();
        assert_eq!(41730060, part2(&input));
    }
}
