use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day04.txt").expect("missing input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn works(chars: &[char], p: usize) -> bool {
    let mut slots = vec!['?'; p];

    for (i, &c) in chars.iter().enumerate() {
        if c == '?' {continue;}
        let slot = i % p;
        if slots[slot] == '?' {slots[slot] = c;}
        else if slots[slot] != c { return false;}

    }
    true
}

fn min_instructions(chars: &[char]) -> usize {
    for p in 1..=chars.len() {
        if works(chars, p) {
            return p;
        }
    }
    chars.len()
}

fn part1(input: &str) -> i64 {
    let mut total = 0;
    for line in input.trim().lines() {
        let chars: Vec<char> = line.chars().collect();
        total += min_instructions(&chars) as i64;
    }
    total
}

fn part2(input: &str) -> i64 {
    let chars: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    min_instructions(&chars) as i64
}