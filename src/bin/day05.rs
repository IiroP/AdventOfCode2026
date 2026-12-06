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

enum Button {
    Basic(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Oct,
    Back,
}

impl Button {
    fn press(&self, value: u64) -> u64 {
        let result = match self {
            Button::Basic(n) => format!("{value}{n}").parse().unwrap(),
            Button::Multiply(n) => value * n,
            Button::Divide(n) => value / n,
            Button::Oct => format!("{:o}", value).parse().unwrap(),
            Button::Back => value / 10,
            Button::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
        };
        // limit to 4 digits
        if result.to_string().len() > 4 {
            value
        } else {
            result
        }
    }
}

// Parse input
fn process_input(input: Vec<String>) -> Vec<Button> {
    let regex_multiply = Regex::new(r"\*(\d)").unwrap();
    let regex_div = Regex::new(r"\/(\d)").unwrap();
    let regex_replace = Regex::new(r"(\d)->(\d)").unwrap();
    input[0]
        .replace("[", "")
        .replace("]", "")
        .split(" ")
        .map(|s| {
            if let Some(cap) = regex_multiply.captures(s) {
                Button::Multiply(cap[1].parse::<u64>().unwrap())
            } else if let Some(cap) = regex_div.captures(s) {
                Button::Divide(cap[1].parse::<u64>().unwrap())
            } else if let Some(cap) = regex_replace.captures(s) {
                Button::Replace(cap[1].parse().unwrap(), cap[2].parse().unwrap())
            } else if s == "oct" {
                Button::Oct
            } else if s == "bksp" {
                Button::Back
            } else {
                Button::Basic(s.parse().unwrap())
            }
        })
        .collect()
}

// Parse sample input
fn _sample_input() -> Vec<Button> {
    let data = vec!["[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()];
    process_input(data)
}

// Parse day's input
fn day_input() -> Vec<Button> {
    process_input(read_input(DAY))
}

fn part1(input: &Vec<Button>) -> u64 {
    (1..=3)
        .flat_map(|n| {
            (1..=n)
                .map(|_| input.iter())
                .multi_cartesian_product()
                .map(|pr| pr.iter().fold(0, |acc, &k| k.press(acc)))
        })
        .unique()
        .sum()
}

fn part2(input: &Vec<Button>) -> u64 {
    let mut checked = HashSet::new();
    let mut queue = vec![0 as u64];
    while !queue.is_empty() {
        let num = queue.pop().unwrap();
        if checked.contains(&num) {
            continue;
        }
        checked.insert(num);
        input.iter().for_each(|key| {
            queue.push(key.press(num));
        })
    }
    checked.iter().sum()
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
