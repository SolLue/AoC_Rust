use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day Eight");

    let input = read_input("day_eight.txt");
    let input_vec_str: Vec<&str> = input.lines().collect();
    let mut seed: &str = "";
    let mut start: u16 = 0;
    let mut length: u16 = 0;

    for string in input_vec_str {
        let temp: Vec<&str> = string.split(":").collect();
        if string.contains("Seed") {
            seed = temp[1].trim();
        } else if string.contains("start") {
            start = temp[1].trim().parse::<u16>().unwrap();
        } else if string.contains("length") {
            length = temp[1].trim().parse::<u16>().unwrap();
        }
    }

    let result_one = part_one(seed, start, length);
    println!("Day Eight, Part One: {}", result_one);

    let result_two = part_two(seed, start, length);
    println!("Day Eight, Part Two: {}", result_two);
}

fn part_one(seed: &str, start: u16, length: u16) -> String {
    let seed_bytes: &[u8] = seed.as_bytes();
    let mut long_password: Vec<u8> = seed_bytes.to_vec();
    let mut n = 1;

    while long_password.len() < (start + length).into() {
        let mut temp: Vec<u8> = vec![];
        for i in n..(n + n) {
            temp.push(long_password[(i - 1) as usize]);
        }
        temp.reverse();
        long_password.extend_from_slice(&temp);
        n += 1;
    }

    let generated_password = str::from_utf8(&long_password).unwrap();
    let u_start: usize = (start - 1) as usize;
    let u_length: usize = (start + length - 1) as usize;

    generated_password[u_start..u_length].to_string()
}

fn part_two(seed: &str, start: u16, length: u16) -> String {
    let seed_bytes: &[u8] = seed.as_bytes();
    let mut long_password: Vec<u8> = Vec::new();
    let length_bigger = length as u64;
    let anustart: u64 = 100000000000000 + start as u64;
    for mut i in anustart - 1..(anustart + length_bigger - 1) {
        while i >= seed_bytes.len() as u64 {
            // I do not claim to understand the math.
            let m = i - seed_bytes.len() as u64;
            let n = (1 + 8 * m).isqrt().div_ceil(2);
            let j = m - n * (n - 1) / 2;
            i = 2 * n - 2 - j;
        }
        long_password.push(seed_bytes[i as usize]);
    }
    String::from_utf8(long_password).unwrap()
}
