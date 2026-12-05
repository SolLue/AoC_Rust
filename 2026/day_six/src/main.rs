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

    let result_one = part_one(&input);
    println!("Day Six, Part One: {}", result_one);

//    let result_two = part_two(&input);
//    println!("Day Six, Part Two: {}", result_two);
}

fn part_one(input: &str) -> u64 {
    1
}

//fn part_two(input: &str) -> u64 {
//    1
//}
