use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").expect("missing input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input.trim().lines().map(|l| l.chars().collect()).collect()
}

fn is_tree(grid: &Vec<Vec<char>>, r: i64, c: i64) -> bool {
    r >= 0 && c >= 0
        && (r as usize) < grid.len()
        && (c as usize) < grid[0].len()
        && grid[r as usize][c as usize] == '#'
}

fn part1(input: &str) -> i64 {
    let grid = parse_grid(input);
    let rows = grid.len();
    let cols = grid[0].len();
    let mut count: i64 = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '#' {
                for s in 1..(rows - r).min(cols - c) {
                    if grid[r][c + s] == '#' && grid[r + s][c] == '#' && grid[r + s][c + s] == '#' {count += 1}
                }
            }
        }
    }
    count
}

fn part2(input: &str) -> i64 {
    let grid = parse_grid(input);
    let rows = grid.len() as i64;
    let cols = grid[0].len() as i64;
    let mut count: i64 = 0;

    for r in 0..rows {
        for c in 0..cols {
            if !is_tree(&grid, r as i64, c as i64) {
                continue;
            }
            for a in 0..rows {
                for b in 1..cols {
                    if is_tree(&grid, r + a, c + b)
                        && is_tree(&grid, r + a + b, c + b - a)
                        && is_tree(&grid, r + b, c - a)
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}