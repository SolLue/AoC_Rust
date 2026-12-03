use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day Three");

    let input = read_input("day_three.txt");
    let input_vec: Vec<&str> = input.split_whitespace().collect();

    let mut grid: Vec<Vec<char>> = Vec::new();
    for string in &input_vec {
        grid.push(string.chars().collect());
    }

    let result_one = part_one(&grid);
    println!("Day Three, Part One: {}", result_one);

    let result_two = part_two(&grid);
    println!("Day Three, Part Two: {}", result_two);
}

// [i, j]
fn part_one(grid: &[Vec<char>]) -> u64 {
    let mut squares = 0;
    for (i, string) in grid.iter().enumerate() {
        for (j, char) in string.iter().enumerate() {
            if *char == '#' {
                let amount = squares_found_part_one(grid, j, i);
                squares += amount;
            }
        }
    }
    squares
}

#[rustfmt::skip]
fn squares_found_part_one(grid: &[Vec<char>], x: usize, y: usize) -> u64 {
    let mut amount = 0;
    let string = &grid[y];
    for (j, chara) in string.clone().into_iter().enumerate() {
        if chara == '#' && x < j {
            let distance = j - x;
            if y + distance < grid.len() && grid[y + distance][x] == '#' && grid[y + distance][j] == '#' {
                amount += 1;
            }
        }
    }
    amount
}

fn part_two(grid: &[Vec<char>]) -> u64 {
    let mut squares = 0;
    for (i, string) in grid.iter().enumerate() {
        for (j, char) in string.iter().enumerate() {
            if *char == '#' {
                let grid_sliced = &grid[i..].to_vec();
                let amount = squares_found_part_two(grid_sliced, j);
                squares += amount;
            }
        }
    }
    squares
}

#[rustfmt::skip]
fn squares_found_part_two(grid: &[Vec<char>], x: usize) -> u64 {
    let mut amount = 0;
    for (i, string) in grid.iter().enumerate() {
        for (j, chara) in string.iter().enumerate() {
            if *chara == '#' && x < j {
                let distance_x = j - x;
                let distance_y = i; // y == 0
                if i + distance_x < grid.len() && j >= distance_y + distance_x {
                    // Third and fourth point
                    if grid[i + distance_x][j - distance_y] == '#' && grid[i + distance_x - distance_y][j - distance_y - distance_x] == '#' {
                        amount += 1;
                    }
                }
            }
        }
    }
    amount
}
