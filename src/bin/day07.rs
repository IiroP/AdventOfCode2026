use std::collections::{HashMap, VecDeque};

use aoc2026::common::read_input;
use regex::Regex;

const DAY: u32 = 7;

pub fn main() {
    let input = day_input();
    let part1_result = part1(&input);
    println!("Day {DAY}, part 1: {part1_result:?}");
    let part2_result = part2(&input);
    println!("Day {DAY}, part 2: {part2_result:?}");
}

#[derive(Clone, Debug)]
enum Location {
    Exact(i64, i64),
    Between(String, String),
    Offset(i64, i64, String),
}

// Parse input
fn process_input(input: Vec<String>) -> HashMap<String, Location> {
    let at_pattern = Regex::new(r"^(.*) is at (.*),(.*)$").unwrap();
    let between_pattern = Regex::new(r"^(.*) is between (.*) and (.*)$").unwrap();
    let offset_pattern = Regex::new(r"^(.*) is (.*),(.*) from (.*)$").unwrap();
    HashMap::from_iter(input.iter().map(|row| {
        if let Some(cap) = at_pattern.captures(row) {
            (
                cap[1].to_string(),
                Location::Exact(cap[2].parse().unwrap(), cap[3].parse().unwrap()),
            )
        } else if let Some(cap) = between_pattern.captures(row) {
            (
                cap[1].to_string(),
                Location::Between(cap[2].to_string(), cap[3].to_string()),
            )
        } else if let Some(cap) = offset_pattern.captures(row) {
            (
                cap[1].to_string(),
                Location::Offset(
                    cap[2].parse().unwrap(),
                    cap[3].parse().unwrap(),
                    cap[4].to_string(),
                ),
            )
        } else {
            panic!("Invalid input");
        }
    }))
}

// Parse sample input
fn _sample_input() -> HashMap<String, Location> {
    let data = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
        .split('\n')
        .map(|s| s.to_string())
        .collect();
    process_input(data)
}

// Parse day's input
fn day_input() -> HashMap<String, Location> {
    process_input(read_input(DAY))
}

fn find_position(input: &HashMap<String, Location>, key: &str) -> (i64, i64) {
    let mut positions = input.clone();
    let mut queue = VecDeque::new();
    queue.push_back(key.to_string());
    let mut last = false;
    while queue.len() > 0 || !last {
        if queue.len() == 0 {
            last = true;
            queue.push_back(key.to_string());
        }
        let current = queue.pop_front().unwrap();
        match &positions[&current] {
            Location::Exact(_, _) => continue,
            Location::Between(a, b) => {
                println!("Between {current} {a} {b}");
                let pos_a = &positions[a];
                let pos_b = &positions[b];
                match (pos_a, pos_b) {
                    (Location::Exact(x0, y0), Location::Exact(x1, y1)) => {
                        let new = Location::Exact((*x0 + *x1) / 2, (*y0 + *y1) / 2);
                        positions.insert(current.clone(), new);
                    }
                    (Location::Exact(_, _), _) => {
                        queue.push_back(b.clone());
                        queue.push_back(current.clone());
                    }
                    (_, Location::Exact(_, _)) => {
                        queue.push_back(a.clone());
                        queue.push_back(current.clone());
                    }
                    _ => {
                        queue.push_back(a.clone());
                        queue.push_back(b.clone());
                        queue.push_back(current.clone());
                    }
                }
            }
            Location::Offset(x, y, key) => match &positions[key] {
                Location::Exact(x0, y0) => {
                    let new = Location::Exact(x0 + x, y0 + y);
                    positions.insert(current.clone(), new);
                }
                _ => queue.push_back(key.clone()),
            },
        }
    }
    match positions[key] {
        Location::Exact(x, y) => (x, y),
        _ => panic!("{key} not exact"),
    }
}

fn part1(input: &HashMap<String, Location>) -> (i64, i64) {
    find_position(input, "SHOVEL")
}

fn part2(input: &HashMap<String, Location>) -> (i64, i64) {
    find_position(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = _sample_input();
        assert_eq!((10185, 13797), part1(&input));
    }

    #[test]
    fn real_part1() {
        let input = day_input();
        assert_eq!((19379, 10762), part1(&input));
    }

    #[test]
    fn real_part2() {
        let input = day_input();
        assert_eq!((0, 0), part2(&input));
    }
}
