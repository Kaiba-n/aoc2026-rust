use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").expect("missing input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn color_index(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown color: {c}"),
    }
}

fn rank(c: i64) -> i64 {
    match c {
        0 => 0,
        5 => 1,
        4 => 2,
        3 => 3,
        2 => 4,
        1 => 5,
        _ => panic!("bad color {c}"),
    }
}

fn travel(colors: &[i64]) -> i64 {
    let mut current: i64 = 0;
    let mut total: i64 = 0;

    for &target in colors {
        let holder = (target - current).rem_euclid(6);
        if holder == 0 {
            total += 6;
        } else {
            total += holder;
        }
        current = target;
    }

    total
}

fn part1(input: &str) -> i64 {
    let colors: Vec<i64> = input.trim().chars().map(color_index).collect();
    travel(&colors)
}

fn part2(input: &str) -> i64 {
    let mut colors: Vec<i64> = input.trim().chars().map(color_index).collect();
    colors.sort_by_key(|&c| rank(c));
    travel(&colors)
}