use std::fs;
use std::path::PathBuf;

//#[rustfmt::skip]

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day Four");

    let mut input = read_input("day_four.txt");
    let input_vec: Vec<&str> = input.split_whitespace().collect();

    let result_one = part_one(&input_vec);
    println!("Day Four, Part One: {}", result_one);

    input.retain(|c| !c.is_ascii_whitespace());
    let result_two = part_two(&input);
    println!("Day Four, Part Two: {}", result_two);
}

fn part_one(barcodes: &[&str]) -> u64 {
    let mut amount_instructions = 0;
    for barcode in barcodes.iter() {
        for k in 1..=barcode.len() {
            if works(barcode, k) {
                amount_instructions += k;
                break;
            }
        }
    }
    amount_instructions.try_into().unwrap()
}

fn works(line: &str, k: usize) -> bool {
    let mut slots: Vec<Option<char>> = vec![None; k];

    for (i, c) in line.chars().enumerate() {
        if c != '?' {
            match slots[i % k] {
                None => slots[i % k] = Some(c),
                Some(colour) if colour != c => return false,
                Some(_) => {}
            }
        }
    }
    true
}

fn part_two(barcode: &str) -> u64 {
    let mut amount_instructions = 0;
    for k in 1..=barcode.len() {
        if works(barcode, k) {
            amount_instructions += k;
            break;
        }
    }
    amount_instructions.try_into().unwrap()
}
