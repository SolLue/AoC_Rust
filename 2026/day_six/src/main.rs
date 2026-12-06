use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day Six");

    let input = read_input("day_six.txt");
    let input_vet: Vec<_> = input.split_whitespace().collect();
    let mut lights: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in input_vet {
        let mut vec: Vec<u64> = vec![];
        let mut string = line.replace("-", " ");
        let mut temp_vec: Vec<_> = string.split_whitespace().collect();
        let id = temp_vec[0].parse::<u64>().unwrap();
        string = temp_vec[1].replace(",", " ");
        temp_vec = string.split_whitespace().collect();
        for i in temp_vec {
            vec.push(i.parse::<u64>().unwrap());
        }
        lights.insert(id, vec);
    }
    let mut full_lights: HashMap<u64, HashSet<u64>> = HashMap::new();
    for (id, neighbours) in &lights {
        for n in neighbours {
            full_lights.entry(*id).or_default().insert(*n);
            full_lights.entry(*n).or_default().insert(*id);
        }
    }
    let grid = fill_grid(full_lights);

    let result_one = part_one(grid.clone());
    println!("Day Six, Part One: {}", result_one);

    let (result_two_x, result_two_y) = part_two(grid.clone());
    println!("Day Six, Part Two: {},{}", result_two_x, result_two_y);
}

fn part_one(grid: Vec<Vec<u64>>) -> u64 {
    let size = grid[0].len();
    grid[size / 2][size / 2]
}

fn fill_grid(full_lights: HashMap<u64, HashSet<u64>>) -> Vec<Vec<u64>> {
    let snapshot = full_lights.clone();

    let mut grid = vec![vec![]];
    for (id, neighbours) in &snapshot {
        // Choose first corner
        if neighbours.len() == 2 {
            grid[0].push(*id);
            break;
        }
    }
    let mut visited = HashSet::new();
    visited.insert(grid[0][0]);
    // First row
    let mut done = false;
    while !done {
        let current = *grid[0].last().unwrap();
        let neighbours = &full_lights[&current];
        let next = *neighbours
            .iter()
            .find(|x| !visited.contains(*x) && full_lights[*x].len() <= 3)
            .unwrap();
        grid[0].push(next);

        visited.insert(next);
        if full_lights[&next].len() == 2 {
            done = true;
        }
    }
    let mut current_row: Vec<u64> = grid[0].clone();
    while visited.len() < full_lights.len() {
        let mut next_row: Vec<u64> = Vec::new();

        for id in &current_row {
            let neighbours = full_lights.get(id).unwrap();
            let next = *neighbours.iter().find(|x| !visited.contains(*x)).unwrap();
            next_row.push(next);
            visited.insert(next);
        }
        grid.push(next_row.clone());
        current_row = next_row;
    }
    grid
}

fn part_two(grid: Vec<Vec<u64>>) -> (i64, i64) {
    let (id1_x, id1_y) = (47, 30);
    let (id2_x, id2_y) = (29, 59);
    let (id3_x, id3_y) = (56, 35);
    let last_id = 2026;
    let mut coordinates: HashMap<u64, (i64, i64)> = HashMap::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, _val) in row.iter().enumerate() {
            if grid[r][c] == 1 {
                coordinates.insert(1, (r as i64, c as i64));
            } else if grid[r][c] == 2 {
                coordinates.insert(2, (r as i64, c as i64));
            } else if grid[r][c] == 3 {
                coordinates.insert(3, (r as i64, c as i64));
            } else if grid[r][c] == last_id {
                coordinates.insert(last_id, (r as i64, c as i64));
            }
        }
    }

    let offset = |id: u64| {
        (
            coordinates[&id].0 - coordinates[&1].0,
            coordinates[&id].1 - coordinates[&1].1,
        )
    };
    let (grid_id2, grid_id3, grid_id2026) = (offset(2), offset(3), offset(last_id));

    let (goal2, goal3) = (
        (id2_x - id1_x, id2_y - id1_y),
        (id3_x - id1_x, id3_y - id1_y),
    );
    // All different orientations it can be
    let orientations: [(i64, i64, i64, i64); 8] = [
        (1, 0, 0, 1),
        (1, 0, 0, -1),
        (-1, 0, 0, 1),
        (-1, 0, 0, -1),
        (0, 1, 1, 0),
        (0, 1, -1, 0),
        (0, -1, 1, 0),
        (0, -1, -1, 0),
    ];

    let apply = |o: (i64, i64, i64, i64), k: i64, (dr, dc): (i64, i64)| {
        (k * (o.0 * dr + o.1 * dc), k * (o.2 * dr + o.3 * dc))
    };

    let (mut x, mut y): (i64, i64) = (0, 0);
    for &i in &orientations {
        for j in 1..=20 {
            if apply(i, j, grid_id2) == goal2 && apply(i, j, grid_id3) == goal3 {
                let (dx, dy) = apply(i, j, grid_id2026);
                x = id1_x + dx;
                y = id1_y + dy;
            }
        }
    }
    (x, y)
}
