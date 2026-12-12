use std::collections::{HashMap, HashSet};

use aoc2026::common::read_input;
use itertools::Itertools;

const DAY: u32 = 6;

pub fn main() {
    let input = day_input();
    let part1_result = part1(&input);
    println!("Day {DAY}, part 1: {part1_result}");
    let part2_result = part2(&input);
    println!("Day {DAY}, part 2: {:?}", part2_result);
}

// Parse input
fn process_input(input: Vec<String>) -> Vec<(usize, Vec<usize>)> {
    input
        .iter()
        .map(|line| {
            let parts = line.split('-').collect_vec();
            let id = parts[0].parse::<usize>().unwrap();
            let connections = parts[1]
                .split(',')
                .map(|a| a.parse::<usize>().unwrap())
                .collect_vec();
            (id, connections)
        })
        .collect_vec()
}

// Parse sample input
fn _sample_input() -> Vec<(usize, Vec<usize>)> {
    let data = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
    .split('\n')
    .map(|s| s.to_string())
    .collect();
    process_input(data)
}

// Parse day's input
fn day_input() -> Vec<(usize, Vec<usize>)> {
    process_input(read_input(DAY))
}

fn distances(start: usize, connections: &HashMap<usize, HashSet<usize>>) -> HashMap<usize, usize> {
    let mut dist = HashMap::new();
    let mut queue = vec![start];
    dist.insert(start, 0);
    while queue.len() > 0 {
        let v = queue.remove(0);
        connections[&v].iter().for_each(|&u| {
            if !dist.contains_key(&u) {
                dist.insert(u, dist[&v] + 1);
                queue.push(u);
            }
        });
    }
    dist
}

fn find_coordinates(target: (i64, i64), pos1: (i64, i64), pos2: (i64, i64)) -> (i64, i64) {
    let a = (47, 30);
    let b = (29, 59);
    let x_diff = pos2.0 - pos1.0;
    let y_diff = pos2.1 - pos1.1;

    // Check if x and y need swapping
    let mut swap_xy = false;
    if y_diff.abs() == (a.0 - b.0) {
        swap_xy = true;
    }

    // Compute new coordinates
    let new_x = if x_diff < 0 {
        a.0 + (target.0 - pos1.0)
    } else {
        a.0 - (target.0 - pos1.0)
    };
    let new_y = if y_diff > 0 {
        a.1 + (target.1 - pos1.1)
    } else {
        a.1 - (target.1 - pos1.1)
    };

    if swap_xy {
        (new_y, new_x)
    } else {
        (new_x, new_y)
    }
}

fn part1(input: &Vec<(usize, Vec<usize>)>) -> usize {
    let mut connections: HashMap<usize, HashSet<usize>> = HashMap::from_iter(
        input
            .iter()
            .map(|(i, c)| (*i, HashSet::from_iter(c.into_iter().cloned()))),
    );
    input.iter().for_each(|(i, c)| {
        c.iter().for_each(|&a| {
            connections
                .entry(a)
                .and_modify(|set| {
                    set.insert(*i);
                })
                .or_insert(HashSet::from([*i]));
        });
    });
    let n = (connections.len() as f64).sqrt() as usize;

    // Find corners
    let corners = connections
        .iter()
        .filter_map(|(i, set)| if set.len() == 2 { Some(*i) } else { None })
        .collect_vec();

    // Start from a corner, move diagonally
    let mut path = HashSet::new();
    let mut current = corners[0];
    let mut steps = 0;
    while steps < (n - 1) / 2 {
        //println!("{steps} at {current} of {n}");
        steps += 1;
        path.insert(current);
        let options = connections[&current]
            .iter()
            .filter(|i| !path.contains(i))
            .flat_map(|i| connections[&i].iter())
            .filter(|&i| !path.contains(i))
            .sorted()
            .collect_vec();
        // Select option that can be reached from two neighbors
        current = *options.windows(2).find(|&pair| pair[0] == pair[1]).unwrap()[0];
        // Exclude all potential options since they are not in the diagonal
        path.extend(options.iter().cloned());
    }
    current
}

fn part2(input: &Vec<(usize, Vec<usize>)>) -> (i64, i64) {
    let mut connections: HashMap<usize, HashSet<usize>> = HashMap::from_iter(
        input
            .iter()
            .map(|(i, c)| (*i, HashSet::from_iter(c.into_iter().cloned()))),
    );
    input.iter().for_each(|(i, c)| {
        c.iter().for_each(|&a| {
            connections
                .entry(a)
                .and_modify(|set| {
                    set.insert(*i);
                })
                .or_insert(HashSet::from([*i]));
        });
    });
    let n = (connections.len() as f64).sqrt() as usize;

    // Find corners
    let corners = connections
        .iter()
        .filter_map(|(i, set)| if set.len() == 2 { Some(*i) } else { None })
        .collect_vec();

    let dist1 = distances(corners[0], &connections);
    // Do not pick the opposite corner
    let corner2 = if dist1[&corners[1]] > dist1[&corners[2]] {
        corners[2]
    } else {
        corners[1]
    };
    let dist2 = distances(corner2, &connections);

    // Compute coordinates for 1, 2 and 2026
    let y1 = ((dist1[&1] + dist2[&1] - (n + 1)) / 2) as i64;
    let x1 = dist1[&1] as i64 - y1;

    let y2 = ((dist1[&2] + dist2[&2] - (n + 1)) / 2) as i64;
    let x2 = dist1[&2] as i64 - y2;

    let y2026 = ((dist1[&2026] + dist2[&2026] - (n + 1)) / 2) as i64;
    let x2026 = dist1[&2026] as i64 - y2026;

    find_coordinates((x2026, y2026), (x1, y1), (x2, y2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = _sample_input();
        assert_eq!(6, part1(&input));
    }

    #[test]
    fn test_part2() {
        assert_eq!((56, 35), find_coordinates((37, 30), (28, 35), (10, 6)));
    }

    #[test]
    fn real_part1() {
        let input = day_input();
        assert_eq!(1245, part1(&input));
    }

    #[test]
    fn real_part2() {
        let input = day_input();
        assert_eq!((39, 40), part2(&input));
    }
}
