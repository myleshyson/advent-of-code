use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::ops::Mul;
use std::process::exit;

use a2026::aoc::get_input;

fn main() {
    part1and2();
}

fn part1and2() {
    let input = match get_input(1) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("request failed: {e}");
            exit(1);
        }
    };

    let mut map: BTreeMap<u64, u64> = BTreeMap::new();

    input
        .split_whitespace()
        .map(|num_str| num_str.trim().parse::<u64>().unwrap())
        .for_each(|num| *map.entry(num).or_insert(0) += 1);

    let mut entries: Vec<(u64, u64)> = map.into_iter().collect();
    entries.sort_by_key(|&(_, count)| Reverse(count));

    let answer1 = entries
        .iter()
        .take(3)
        .fold(1, |accum, (key, _)| accum.mul(*key));

    let answer2 = entries
        .iter()
        .rev()
        .take(3)
        .fold(1, |accum, (key, _)| accum.mul(*key));

    println!("day1 part1: {answer1}");
    println!("day1 part2: {answer2}");
}
