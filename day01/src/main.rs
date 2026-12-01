use std::collections::HashMap;

use solver::solver;

fn part1(input: &str) -> i64 {
    let ids: Vec<i64> = input.lines().map(|s| s.parse().unwrap()).collect();
    let mut counts = HashMap::<i64, i64>::new();
    for n in &ids {
        *counts.entry(*n).or_insert(0) += 1;
    }
    let mut unique_ids = counts.keys().copied().collect::<Vec<i64>>();
    unique_ids.sort_by_key(|n| counts.get(n).unwrap());
    let l = unique_ids.len();
    unique_ids[l - 1] * unique_ids[l - 2] * unique_ids[l - 3]
}

fn part2(input: &str) -> i64 {
    let ids: Vec<i64> = input.lines().map(|s| s.parse().unwrap()).collect();
    let mut counts = HashMap::<i64, i64>::new();
    for n in &ids {
        *counts.entry(*n).or_insert(0) += 1;
    }
    let mut unique_ids = counts.keys().copied().collect::<Vec<i64>>();
    unique_ids.sort_by_key(|n| counts.get(n).unwrap());
    unique_ids[0] * unique_ids[1] * unique_ids[2]
}

fn main() {
    let input = include_str!("../input.txt");
    solver([part1, part2], input);
}
