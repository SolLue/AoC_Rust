use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2021").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2021 - Day Four");

    let input = read_input("day_four.txt");

    let mut random_numbers: Vec<i8> = vec![];
    let mut bingo_boards: Vec<Vec<Vec<i8>>> = vec![];
    let mut random_numbers_found = false;
    let mut counter = 0;
    let mut temp: Vec<Vec<i8>> = vec![];

    for line in input.lines() {
        if !random_numbers_found {
            random_numbers = line
                .split(",")
                .map(|num| num.parse::<i8>().unwrap())
                .collect();
            random_numbers_found = true;
        } else if !line.is_empty() {
            let temp_bingo: Vec<i8> = line
                .split_whitespace()
                .map(|num| num.trim().parse::<i8>().unwrap())
                .collect();
            temp.push(temp_bingo);
            counter += 1;
        } else if counter != 0 {
            bingo_boards.push(temp);
            temp = vec![];
            counter = 0;
        }
    }
    bingo_boards.push(temp);

    let result_one = part_one(&random_numbers, &bingo_boards);
    println!("Day Four, Part One: {}", result_one);

    //let result_two = part_two(&instructions_str);
    //println!("Day Four, Part Two: {}", result_two);
}

fn part_one(random_numbers: &[i8], bingo_boards: &[Vec<Vec<i8>>]) -> i64 {
    let mut winner_board_number: i32 = -1;
    let mut random_nr_to_last: Vec<i8> = vec![];
    let mut bingo_boards_str: Vec<Vec<Vec<char>>> = vec![];
    let mut last_number: i32 = -1;
    for _i in 0..bingo_boards.len() {
        bingo_boards_str.push(vec![vec!['O'; 5]; 5]);
    }

    for number in random_numbers {
        for n in 0..bingo_boards.len() {
            for i in 0..bingo_boards[n].len() {
                for j in 0..bingo_boards[n][i].len() {
                    if *number == bingo_boards[n][i][j] {
                        bingo_boards_str[n][i][j] = 'X';
                    }
                }
            }
        }
        random_nr_to_last.push(*number);
        winner_board_number = check_for_winner(&mut bingo_boards_str);
        if winner_board_number != -1 {
            last_number = i32::from(*number);
            break;
        }
    }

    let mut sum: i32 = 0;
    for row in &bingo_boards[winner_board_number as usize] {
        for cell in row {
            if !random_nr_to_last.contains(cell) {
                sum += *cell as i32;
            }
        }
    }
    (sum * last_number).into()
}

fn check_for_winner(bingo_boards_str: &mut [Vec<Vec<char>>]) -> i32 {
    for (n, board) in bingo_boards_str.iter().enumerate() {
        // Horizontal (rows)
        for row in board {
            if row.iter().filter(|&&c| c == 'X').count() == 5 {
                return n as i32;
            }
        }
        // Vertical (columns)
        for col in 0..5 {
            if board.iter().filter(|row| row[col] == 'X').count() == 5 {
                return n as i32;
            }
        }
    }
    -1
}
