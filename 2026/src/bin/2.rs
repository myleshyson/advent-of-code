use std::char;
use std::collections::HashMap;
use std::process::exit;

use a2026::aoc::get_input;

const fn color_key(ch: &char) -> Option<u64> {
    match ch {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn main() {
    let input = match get_input(2) {
        Ok(inp) => inp,
        Err(e) => {
            eprintln!("request failed: {e}");
            exit(1);
        }
    };

    let ans1 = part1(input.as_str().trim());
    let ans2 = part2(input.as_str().trim());

    println!("answer 1: {ans1}");
    println!("answer 2: {ans2}");
}

fn distance(from: u64, to: u64) -> u64 {
    if from == to {
        6
    } else {
        ((to + 6).abs_diff(from)) % 6
    }
}

fn char_to_index(ch: char) -> Option<u64> {
    match ch {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn part1(program: &str) -> u64 {
    let mut total_dist: u64 = 0;
    let mut cur_char: u64 = 0;

    for ch in program.chars() {
        let target = char_to_index(ch).expect("unknown character '{ch}'");
        let stuff = distance(cur_char as u64, target as u64);
        total_dist += stuff;
        cur_char = target;
    }

    total_dist as u64
}

fn part2(program: &str) -> u64 {
    let chars: Vec<char> = program.chars().collect();
    let mut new_input: String = String::new();
    let mut char_map: HashMap<char, u64> = HashMap::new();

    for ch in chars.iter() {
        *char_map.entry(*ch).or_insert(0) += 1;
    }

    let mut cur_char = 'r';

    while new_input.len() < chars.len() {
        let count = char_map[&cur_char];
        let slice = cur_char.clone().to_string().repeat(count as usize);
        new_input += slice.as_str();
        char_map.remove(&cur_char);
        let mut dist = 0;
        let mut new_char = cur_char;
        for ch in char_map.keys() {
            let cur_dist = distance(color_key(&cur_char).unwrap(), color_key(ch).unwrap());
            if cur_dist > dist {
                dist = cur_dist;
                new_char = *ch;
            }
        }
        cur_char = new_char;
    }

    part1(new_input.as_str())
}

mod tests {
    use super::*;

    #[test]
    fn part1_test() {
        let cases = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for case in cases {
            let result = part1(case.0);
            assert_eq!(case.1, result);
        }
    }

    #[test]
    fn distance_test() {
        let cases = [(0, 1, 1), (1, 0, 5), (0, 0, 6)];
        for (from, to, ans) in cases {
            assert_eq!(ans, distance(from, to));
        }
    }

    #[test]
    fn part2_test() {
        let cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input, ans) in cases {
            let result = part2(input);
            assert_eq!(result, ans);
        }
    }
}
