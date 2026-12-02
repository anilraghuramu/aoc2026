use core::panic;
use std::collections::HashMap;

use solver::solver;

fn part1(input: &str) -> i64 {
    let dist_matrix: [i64; 36] = [
        6, 1, 2, 3, 4, 5, //
        5, 6, 1, 2, 3, 4, //
        4, 5, 6, 1, 2, 3, //
        3, 4, 5, 6, 1, 2, //
        2, 3, 4, 5, 6, 1, //
        1, 2, 3, 4, 5, 6, //
    ];
    input
        .trim()
        .chars()
        .map(|c| -> usize {
            match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("invalid colour: {}", c as u32),
            }
        })
        .fold((0_i64, None), |acc, e| {
            (acc.0 + dist_matrix[acc.1.unwrap_or(0) * 6 + e], Some(e))
        })
        .0
}

fn part2(input: &str) -> i64 {
    let mut counts: [i64; 6] = [0, 0, 0, 0, 0, 0];
    input.trim().chars().for_each(|c| match c {
        'r' => counts[0] += 1,
        'o' => counts[1] += 1,
        'y' => counts[2] += 1,
        'g' => counts[3] += 1,
        'b' => counts[4] += 1,
        'v' => counts[5] += 1,
        _ => panic!("invalid colour: {}", c as u32),
    });

    6 * counts.iter().sum::<i64>() - 5
}

fn main() {
    let input = include_str!("../input.txt");
    solver([part1, part2], input);
}
