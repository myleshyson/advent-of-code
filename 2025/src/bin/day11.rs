use std::collections::{HashMap, HashSet};

use aoc_2025::run_day;

fn part1(input: &str) -> u64 {
    let graph: HashMap<&str, Vec<&str>> = input
        .lines()
        .map(|line| line.split(":").collect::<Vec<_>>())
        .map(|parts| {
            (
                parts[0].trim(),
                parts[1].split_whitespace().collect::<Vec<_>>(),
            )
        })
        .collect();

    let mut cache: HashMap<&str, u64> = HashMap::new();
    let mut path: HashSet<&str> = HashSet::new();

    dfs(&graph, &mut cache, "you")
}

fn dfs<'a>(
    graph: &HashMap<&'a str, Vec<&'a str>>,
    cache: &mut HashMap<&'a str, u64>,
    node: &'a str,
) -> u64 {
    if node == "out" {
        return 1;
    }

    if cache.contains_key(node) {
        return *cache.get(node).unwrap();
    }

    let mut count = 0;

    for neighbor in graph.get(node).unwrap() {
        count += dfs(graph, cache, neighbor);
    }

    cache.insert(node, count);
    count
}

fn part2(input: &str) -> u64 {
    let graph: HashMap<&str, Vec<&str>> = input
        .lines()
        .map(|line| line.split(":").collect::<Vec<_>>())
        .map(|parts| {
            (
                parts[0].trim(),
                parts[1].split_whitespace().collect::<Vec<_>>(),
            )
        })
        .collect();

    let mut cache: HashMap<(&str, bool, bool), u64> = HashMap::new();

    dfs_2(&graph, &mut cache, "svr", false, false)
}

fn dfs_2<'a>(
    graph: &HashMap<&'a str, Vec<&'a str>>,
    cache: &mut HashMap<(&'a str, bool, bool), u64>,
    node: &'a str,
    has_fft: bool,
    has_dac: bool,
) -> u64 {
    let has_fft = has_fft || node == "fft";
    let has_dac = has_dac || node == "dac";

    if node == "out" {
        return if has_fft && has_dac { 1 } else { 0 };
    }

    let key = (node, has_fft, has_dac);

    if cache.contains_key(&key) {
        return *cache.get(&key).unwrap();
    }

    let mut count = 0;

    for neighbor in graph.get(node).unwrap() {
        count += dfs_2(graph, cache, neighbor, has_fft, has_dac);
    }

    cache.insert(key, count);

    count
}

fn main() {
    run_day(11, part1, part2);
}
