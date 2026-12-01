use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("missing input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn count_numbers(input: &str) -> HashMap<i64, i64> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let n: i64 = line.trim().parse().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    }
    counts
}

fn part1(input: &str) -> i64 {
    let counts = count_numbers(input);
    let mut pairs: Vec<(i64, i64)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    pairs.iter().take(3).map(|(num, _count)| *num).product::<i64>()
}

fn part2(input: &str) -> i64 {
    let counts = count_numbers(input);
    let mut pairs: Vec<(i64, i64)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| a.1.cmp(&b.1));
    pairs.iter().take(3).map(|(num, _count)| *num).product::<i64>()
}