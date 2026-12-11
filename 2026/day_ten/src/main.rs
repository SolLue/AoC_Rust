use std::fs;
use std::path::PathBuf;
use std::collections::{HashSet, VecDeque};

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day Ten");

    let input = read_input("day_ten.txt");
    let input_vec: Vec<&str> = input.lines().collect();

    let mut grid: Vec<Vec<Vec<char>>> = Vec::new();
    let mut temp: Vec<Vec<char>> = Vec::new();
    for string in &input_vec {
        if string.len() == 0 {
            grid.push(temp);
            temp = Vec::new();
        } else {
            temp.push(string.chars().collect());
        }
    }
    grid.push(temp);

    let result_one = part_one(&grid);
    println!("Day Ten, Part One: {}", result_one);

    let result_two = part_two(&grid);
    println!("Day Ten, Part Two: {}", result_two);
}

const UNREACHABLE: i64 = 1_000_000_000;

fn part_one(grid: &[Vec<Vec<char>>]) -> u128 {
  let mut product: u128 = 1;
    for (i, region) in grid.iter().filter(|g| !g.is_empty()).enumerate() {
        match solve_region(region) {
            Some(moves) => {
                println!("Region {}: {} moves", i + 1, moves);
                product = product
                    .checked_mul(moves as u128)
                    .expect("product overflowed u128");
            }
            None => panic!("Region {} has no valid solution", i + 1),
        }
    }
    product
}

fn part_two(grid: &[Vec<Vec<char>>]) -> u128 {
    let mut product: u128 = 1;
    for (i, region) in grid.iter().filter(|g| !g.is_empty()).enumerate() {
        match broadcast_region(region) {
            Some(moves) => {
                println!("Region {}: {} instructions", i + 1, moves);
                product = product
                    .checked_mul(moves as u128)
                    .expect("product overflowed u128");
            }
            None => panic!("Region {} has no valid solution", i + 1),
        }
    }
    product
}

fn passable(c: char) -> bool {
    matches!(c, '.' | 'S' | '@')
}

fn bfs(grid: &[Vec<char>], start: (usize, usize)) -> Vec<Vec<Option<u32>>> {
    let mut dist: Vec<Vec<Option<u32>>> =
        grid.iter().map(|row| vec![None; row.len()]).collect();
    let mut queue = VecDeque::new();

    dist[start.0][start.1] = Some(0);
    queue.push_back(start);

    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].unwrap();
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];
        for (nr, nc) in neighbors {
            let Some(&cell) = grid.get(nr).and_then(|row| row.get(nc)) else {
                continue;
            };
            if passable(cell) && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                queue.push_back((nr, nc));
            }
        }
    }
    dist
}

fn solve_region(grid: &[Vec<char>]) -> Option<i64> {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            match cell {
                '@' => robots.push((r, c)),
                'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }

    if robots.is_empty() {
        return Some(0);
    }
    if robots.len() > shelters.len() {
        return None;
    }

    let cost: Vec<Vec<i64>> = robots
        .iter()
        .map(|&robot| {
            let dist = bfs(grid, robot);
            shelters
                .iter()
                .map(|&(r, c)| dist[r][c].map_or(UNREACHABLE, |d| d as i64))
                .collect()
        })
        .collect();

}
