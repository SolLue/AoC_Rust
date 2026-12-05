use std::collections::HashSet;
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
    println!("2026 - Day Five");

    let input = read_input("day_five.txt");
    let input_vec: Vec<String> = input
        .split_whitespace()
        .map(|s| s.replace(['[', ']'], ""))
        .collect();

    let result_one = part_one(&input_vec);
    println!("Day Five, Part One: {}", result_one);

    let result_two = part_two(&input_vec);
    println!("Day Five, Part Two: {}", result_two);
}

fn part_one(input: &[String]) -> u64 {
    let mut number_seen = HashSet::new();
    number_seen.insert(0); // 0 -> no buttons pressed

    // Press 1
    for instruction in input {
        let current_push1 = get_next_instructions(0, instruction, false);
        number_seen.insert(current_push1);
        // Press 2
        for instruction in input {
            let current_push2 = get_next_instructions(current_push1, instruction, false);
            number_seen.insert(current_push2);
            // Press 3 - stupid? maybe.
            for instruction in input {
                let current_push3 = get_next_instructions(current_push2, instruction, false);
                number_seen.insert(current_push3);
            }
        }
    }
    let mut sum_keys = 0;
    for nr in &number_seen {
        sum_keys += nr;
    }
    sum_keys
}

fn get_next_instructions(current: u64, instruction: &str, part_two: bool) -> u64 {
    let new_current;
    if instruction.len() == 1 {
        if current == 0 {
            new_current = instruction.parse::<u64>().unwrap();
        } else {
            let mut current_string = current.to_string();
            current_string.push_str(instruction);
            new_current = current_string.parse::<u64>().unwrap();
        }
    } else if instruction.contains("*") {
        let nr = instruction.replace("*", "");
        let multiply = nr.parse::<u64>().unwrap();
        new_current = current * multiply;
    } else if instruction.contains("/") {
        let nr = instruction.replace("/", "");
        let divide = nr.parse::<u64>().unwrap();
        new_current = current / divide;
    } else if instruction.contains("-") {
        let (from, to) = instruction.split_once("->").unwrap();
        let current_string = current.to_string().replace(from.trim(), to.trim());
        new_current = current_string.parse::<u64>().unwrap();
    } else if instruction == "oct" {
        let octal = format!("{current:o}");
        new_current = octal.parse::<u64>().unwrap();
    } else {
        new_current = current / 10;
    }
    if part_two && new_current > 9999 {
        return current;
    }
    new_current
}

fn part_two(input: &[String]) -> u64 {
    let mut number_seen = HashSet::new();
    number_seen.insert(0); // 0 -> no buttons pressed
    let mut current_possible = vec![0];

    while !current_possible.is_empty() {
        let mut next = vec![];
        for &i in &current_possible {
            for instruction in input {
                let current_push = get_next_instructions(i, instruction, true);
                if number_seen.insert(current_push) {
                    next.push(current_push);
                }
            }
        }
        current_possible = next;
    }
    let mut sum_keys = 0;
    for nr in &number_seen {
        sum_keys += nr;
    }
    sum_keys
}
