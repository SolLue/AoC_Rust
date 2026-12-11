use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day Eleven");

    let input = read_input("day_eleven.txt");
    let input_vec: Vec<&str> = input.lines().collect();

    let result_one = part_one(&input_vec);
    println!("Day Eleven, Part One: {}", result_one);

    let result_two = part_two(&input_vec);
    println!("Day Eleven, Part Two: {}", result_two);
}

fn part_one(input: &[&str]) -> i128 {
    let mut acc = 2026;

    for instruction in input {
        acc = parse_instructions(instruction, acc);
    }
    acc
}

fn part_two(input: &[&str]) -> i128 {
    let mut ranges: Vec<(i128, i128)> = vec![(2026, 2026)];
    for instruction in input.iter().rev() {
        let temp: Vec<&str> = instruction.split_whitespace().collect();

        let operation: &str = temp[3].trim();
        let mut new_ranges: Vec<(i128, i128)> = vec![];

        let x: i128 = if temp[2].trim() == "acc" {
            temp[4].parse::<i128>().unwrap()
        } else {
            temp[2].parse::<i128>().unwrap()
        };
        for (low, high) in ranges.iter() {
            let (a, b): (i128, i128);
            if operation == "+" {
                a = low - x;
                b = high - x;
            } else {
                a = x - high;
                b = x - low;
            }
            if instruction.contains("if") {
                let compare_to = temp[8].parse::<i128>().unwrap();
                if instruction.contains("<") {
                    new_ranges.push((a, b.min(&compare_to - 1)));
                    new_ranges.push((*low.max(&compare_to), *high));
                } else if instruction.contains(">") {
                    new_ranges.push((a.max(&compare_to + 1), b));
                    new_ranges.push((*low, *high.min(&compare_to)));
                }
            } else {
                new_ranges.push((a, b));
            }
        }
        ranges = merge_ranges(new_ranges);
    }

    let mut sum_intervalls: i128 = 0;
    for (low, high) in ranges.iter() {
        sum_intervalls += high - low + 1;
    }
    sum_intervalls
}

fn merge_ranges(mut ranges: Vec<(i128, i128)>) -> Vec<(i128, i128)> {
    let mut merged_ranges: Vec<(i128, i128)> = vec![];
    ranges.sort_by_key(|k| k.0);

    for (low, high) in ranges.iter() {
        if low <= high {
            let length = merged_ranges.len();
            if length == 0 {
                merged_ranges.push((*low, *high));
            } else {
                let (last_low, last_high): (i128, i128) =
                    (merged_ranges[length - 1].0, merged_ranges[length - 1].1);
                if *low <= last_high + 1 {
                    merged_ranges[length - 1] = (last_low, *high.max(&last_high));
                } else {
                    merged_ranges.push((*low, *high));
                }
            }
        }
    }
    merged_ranges
}

fn parse_instructions(instruction: &str, acc: i128) -> i128 {
    let result: i128;
    let temp: Vec<&str> = instruction.split_whitespace().collect();
    let first: i128;
    let second: i128;
    let operation: &str = temp[3].trim();
    let mut execute = true;
    if temp[2].trim() == "acc" {
        first = acc;
        second = temp[4].parse::<i128>().unwrap();
    } else {
        second = acc;
        first = temp[2].parse::<i128>().unwrap();
    }

    if instruction.contains("if") {
        let compare_to = temp[8].parse::<i128>().unwrap();
        if instruction.contains("<") {
            execute = acc < compare_to;
        } else if instruction.contains(">") {
            execute = acc > compare_to;
        }
    }

    if execute {
        if operation == "-" {
            result = first - second;
        } else {
            result = first + second;
        }
    } else {
        result = acc;
    }
    result
}
