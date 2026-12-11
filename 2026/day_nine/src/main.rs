use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day Nine");

    let input = read_input("day_nine.txt");
    let input_vec: Vec<&str> = input.lines().collect();

    let mut grid: Vec<Vec<char>> = Vec::new();
    for string in &input_vec {
        grid.push(string.chars().collect());
    }

    let result_one = part_one(&grid);
    println!("Day Nine, Part One: {}", result_one);

    let result_two = part_two(&grid);
    println!("Day Nine, Part Two: {}", result_two);
}

fn part_one(grid: &[Vec<char>]) -> u64 {
    let mut done = false;
    let mut fixed: Vec<Vec<char>> = grid.to_vec();
    while !done {
        done = true;
        for i in 0..fixed.len() {
            let width = fixed[i].len();
            for j in 0..width {
                if fixed[i][j] == '.' {
                    let chara = get_character(&fixed, i, j);
                    if chara != '.' {
                        fixed[i][j] = chara;
                        done = false;
                    }
                }
            }
        }
    }

    get_time(grid)
}

fn get_time(grid: &[Vec<char>]) -> u64 {
    let mut time: u64 = 0;
    for i in 0..grid.len() {
        let width = grid[i].len();
        for j in 0..width {
            if grid[i][j] == '|' {
                time += 2 * (1 + i as u64 + (j as u64 * 1000))
            } else if grid[i][j] == '-' {
                time += 3 * (1 + i as u64 + (j as u64 * 1000))
            } else if grid[i][j] == 'F' {
                time += 5 * (1 + i as u64 + (j as u64 * 1000))
            } else if grid[i][j] == '7' {
                time += 7 * (1 + i as u64 + (j as u64 * 1000))
            } else if grid[i][j] == 'L' {
                time += 11 * (1 + i as u64 + (j as u64 * 1000))
            } else if grid[i][j] == 'J' {
                time += 13 * (1 + i as u64 + (j as u64 * 1000))            
            }
        }
    }
    time
}

fn at(grid: &[Vec<char>], i: isize, j: isize) -> Option<char> {
    if i < 0 || j < 0 { 
        return None; 
    }
    grid.get(i as usize)?.get(j as usize).copied()
}

fn get_character(grid: &[Vec<char>], i: usize, j: usize) -> char {
    let i_size = i as isize;
    let j_size = j as isize;
    // Possible neighbours
    let neighbors = [
        at(grid, i_size - 1, j_size),
        at(grid, i_size + 1, j_size),
        at(grid, i_size, j_size - 1),
        at(grid, i_size, j_size + 1),
    ];
    
    let toward_position = [
        ['|', 'F', '7'], // up-down
        ['|', 'L', 'J'], // down-up
        ['-', 'F', 'L'], // left-right
        ['-', '7', 'J'], // right-left
    ];

    let mut definite = [false; 4];
    let mut unknown = [false; 4];
    for d in 0..4 {
        match neighbors[d] {
            Some('.') => unknown[d] = true,
            Some(c) if toward_position[d].contains(&c) => definite[d] = true,
            _ => {}
        }
    }

    let definite_count = definite.iter().filter(|&&b| b).count();
    let unknown_count = unknown.iter().filter(|&&b| b).count();

    let connected = if definite_count == 2 {
        definite
    } else if definite_count + unknown_count == 2 {
        [
            definite[0] || unknown[0],
            definite[1] || unknown[1],
            definite[2] || unknown[2],
            definite[3] || unknown[3],
        ]
    } else {
        return '.';
    };

    match (connected[0], connected[1], connected[2], connected[3]) {
        (true, true, false, false) => '|',
        (false, false, true, true) => '-',
        (false, true, false, true) => 'F',
        (false, true, true, false) => '7',
        (true, false, false, true) => 'L',
        (true, false, true, false) => 'J',
        _ => '.',
    }
}

fn part_two(grid: &[Vec<char>]) -> u64 {
    let mut fixed: Vec<Vec<char>> = grid.to_vec();
    let total = fixed.iter().flatten().filter(|&&c| c != '#').count();

    let all_dots: Vec<(usize, usize)> = (0..fixed.len())
        .flat_map(|i| (0..fixed[i].len()).map(move |j| (i, j)))
        .filter(|&(i, j)| fixed[i][j] == '.')
        .collect();
    if !propagate(&mut fixed, all_dots) {
        println!("contradiction in the input");
        return 0;
    }

    let fixed = match solve(fixed, total) {
        Some(board) => board,
        None => {
            println!("no single-circuit solution found");
            return 0;
        }
    };
    get_time(&fixed)
}

fn points_to(grid: &[Vec<char>], i: isize, j: isize, di: isize, dj: isize) -> bool {
    match at(grid, i + di, j + dj).and_then(dirs) {
        Some(d) => d.contains(&(-di, -dj)),
        None => false,
    }
}

fn fits(grid: &[Vec<char>], i: usize, j: usize, shape: char) -> bool {
    let (ii, jj) = (i as isize, j as isize);
    let mine = dirs(shape).unwrap();
    for (di, dj) in mine {
        match at(grid, ii + di, jj + dj) {
            Some('.') => {}
            Some(_) if points_to(grid, ii, jj, di, dj) => {}
            _ => return false,
        }
    }
    for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        if !mine.contains(&(di, dj)) && points_to(grid, ii, jj, di, dj) {
            return false;
        }
    }
    true
}

fn dirs(c: char) -> Option<[(isize, isize); 2]> {
    match c {
        '|' => Some([(-1, 0), (1, 0)]),
        '-' => Some([(0, -1), (0, 1)]),
        'F' => Some([(1, 0), (0, 1)]),
        '7' => Some([(1, 0), (0, -1)]),
        'L' => Some([(-1, 0), (0, 1)]),
        'J' => Some([(-1, 0), (0, -1)]),
        _ => None, // '#' or '.'
    }
}

fn options(grid: &[Vec<char>], i: usize, j: usize) -> Vec<char> {
    ['|', '-', 'F', '7', 'L', 'J']
        .into_iter()
        .filter(|&s| fits(grid, i, j, s))
        .collect()
}

fn propagate(grid: &mut Vec<Vec<char>>, mut queue: Vec<(usize, usize)>) -> bool {
    while let Some((i, j)) = queue.pop() {
        if grid[i][j] == '.' {
            let opts = options(grid, i, j);
            match opts.len() {
                0 => return false,
                1 => {
                    grid[i][j] = opts[0];
                    queue.extend(dot_neighbors(grid, i, j));
                }
                _ => {}
            }
        }
    }
    true
}

fn dot_neighbors(grid: &[Vec<char>], i: usize, j: usize) -> Vec<(usize, usize)> {
    [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .iter()
        .map(|(di, dj)| (i as isize + di, j as isize + dj))
        .filter(|&(ni, nj)| at(grid, ni, nj) == Some('.'))
        .map(|(ni, nj)| (ni as usize, nj as usize))
        .collect()
}

fn has_short_loop(grid: &[Vec<char>], total: usize) -> bool {
    let mut seen = vec![vec![false; grid[0].len()]; grid.len()];
    for si in 0..grid.len() {
        for sj in 0..grid[si].len() {
            if seen[si][sj] || dirs(grid[si][sj]).is_none() {
                continue;
            }
            let start = (si as isize, sj as isize);
            let mut prev = start;
            let first = dirs(grid[si][sj]).unwrap()[0];
            let mut cur = (start.0 + first.0, start.1 + first.1);
            seen[si][sj] = true;
            let mut count = 1;
            loop {
                if cur == start {
                    if count != total {
                        return true;
                    }
                    break;
                }
                let (ci, cj) = (cur.0 as usize, cur.1 as usize);
                let d = match dirs(grid[ci][cj]) {
                    Some(d) => d,
                    None => break,
                };
                if seen[ci][cj] {
                    break;
                }
                seen[ci][cj] = true;
                let next = d
                    .iter()
                    .map(|(di, dj)| (cur.0 + di, cur.1 + dj))
                    .find(|&p| p != prev)
                    .unwrap();
                prev = cur;
                cur = next;
                count += 1;
            }
        }
    }
    false
}

fn solve(grid: Vec<Vec<char>>, total: usize) -> Option<Vec<Vec<char>>> {
    if has_short_loop(&grid, total) {
        return None;
    }

    let mut best: Option<((usize, usize), Vec<char>)> = None;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == '.' {
                let o = options(&grid, i, j);
                if best.as_ref().map_or(true, |b| o.len() < b.1.len()) {
                    best = Some(((i, j), o));
                }
            }
        }
    }
    let ((i, j), opts) = match best {
        None => return Some(grid),
        Some(b) => b,
    };

    for shape in opts {
        let mut g = grid.clone();
        g[i][j] = shape;
        let queue = dot_neighbors(&g, i, j);
        if propagate(&mut g, queue) {
            if let Some(r) = solve(g, total) {
                return Some(r);
            }
        }
    }
    None
}