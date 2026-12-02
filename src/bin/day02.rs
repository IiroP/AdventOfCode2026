use std::collections::{HashMap, HashSet};

use aoc2026::common::read_input;

const DAY: u32 = 2;

pub fn main() {
    let input = day_input();
    let part1_result = part1(&input);
    println!("Day {DAY}, part 1: {part1_result}");
    let part2_result = part2(&input);
    println!("Day {DAY}, part 2: {part2_result}");
}

// Parse input
fn process_input(input: String) -> Vec<char> {
    input.chars().collect()
}

// Parse day's input
fn day_input() -> Vec<char> {
    process_input(read_input(DAY)[0].clone())
}

fn part1(input: &Vec<char>) -> i64 {
    let colors = "roygbv".chars().collect::<Vec<char>>();
    let color_indices: HashMap<&char, usize> =
        colors.iter().enumerate().map(|(i, c)| (c, i)).collect();
    // Calculate distance between each pair of colors
    let distances: HashMap<(char, char), usize> = colors
        .iter()
        .flat_map(|c1| {
            colors.iter().map(|c2| {
                let dist = (color_indices[c2] + color_indices.len() - color_indices[c1])
                    % color_indices.len();
                if dist == 0 {
                    ((*c1, *c2), color_indices.len())
                } else {
                    ((*c1, *c2), dist)
                }
            })
        })
        .collect();
    input
        .windows(2)
        .map(|pair| distances[&(pair[0], pair[1])])
        .sum::<usize>() as i64
        + distances[&('r', input[0])] as i64 // first step
}

fn part2(input: &Vec<char>) -> i64 {
    let colors = "roygbv".chars().collect::<Vec<char>>();
    let color_indices: HashMap<&char, usize> =
        colors.iter().enumerate().map(|(i, c)| (c, i)).collect();
    // Calculate distance between each pair of colors
    let distances: HashMap<(char, char), usize> = colors
        .iter()
        .flat_map(|c1| {
            colors.iter().map(|c2| {
                let dist = (color_indices[c2] + color_indices.len() - color_indices[c1])
                    % color_indices.len();
                if dist == 0 {
                    ((*c1, *c2), color_indices.len())
                } else {
                    ((*c1, *c2), dist)
                }
            })
        })
        .collect();
    // Calculate how many times each color appears in the input.
    let mut counts = input.into_iter().fold(HashMap::new(), |mut counts, value| {
        *counts.entry(*value).or_insert(-1) += 1;
        counts
    });
    let mut current = *colors.iter().find(|a| counts.contains_key(a)).unwrap();
    let mut used = HashSet::from([current]);
    let mut sum = distances[&('r', current)] as i64;
    loop {
        // When first visiting a color, assume that all instances of that color are collected at once
        if counts.contains_key(&current) {
            sum += counts[&current] * color_indices.len() as i64;
            counts.remove(&current);
        }
        // Calculate best option for next color
        let next = colors
            .iter()
            .filter(|c| !used.contains(c) && counts.contains_key(c))
            .map(|c| (distances[&(current, *c)], *c))
            .max();

        // Increment sum with distance to next color, or break the loop
        if let Some((next_dist, next_color)) = next {
            used.insert(current);
            sum += next_dist as i64;
            current = next_color;
        } else {
            break;
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input1 = "obbvb".chars().collect();
        let input2 = "roygbv".chars().collect();
        let input3 = "vbgyor".chars().collect();
        let input4 = "vvvvvv".chars().collect();
        assert_eq!(16, part1(&input1));
        assert_eq!(11, part1(&input2));
        assert_eq!(30, part1(&input3));
        assert_eq!(35, part1(&input4));
    }

    #[test]
    fn test_part2() {
        let input1 = "rybryb".chars().collect();
        let input2 = "vrvbvg".chars().collect();
        let input3 = "groovyyoyo".chars().collect();
        let input4 = "roygbvroygbvroygbv".chars().collect();
        assert_eq!(32, part2(&input1));
        assert_eq!(33, part2(&input2));
        assert_eq!(55, part2(&input3));
        assert_eq!(103, part2(&input4));
    }

    #[test]
    fn real_part1() {
        let input = day_input();
        assert_eq!(3625, part1(&input));
    }

    #[test]
    fn real_part2() {
        let input = day_input();
        assert_eq!(6007, part2(&input));
    }
}
