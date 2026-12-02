use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day Two");

    let input = read_input("day_two.txt");

    let result_one = part_one(&input);
    println!("Day Two, Part One: {}", result_one);

    let result_two = part_two(&input);
    println!("Day Two, Part Two: {}", result_two);
}

fn wroom_robot(program: &str) -> u64 {
    let mut distance = 0;
    let waypoints = "roygbvroygbv";
    let mut current_waypoint = 'r';
    for c in program.chars() {
        let j = waypoints
            .chars()
            .position(|u| u == current_waypoint)
            .unwrap();
        let mut found_next = false;
        while !found_next {
            for (i, w) in waypoints.chars().enumerate() {
                if i > j {
                    distance += 1;
                    if w == c {
                        current_waypoint = c;
                        found_next = true;
                        break;
                    }
                }
            }
        }
    }
    distance
}

fn part_one(program: &str) -> u64 {
    wroom_robot(program)
}

fn part_two(program: &str) -> u64 {
    let mut modified_program = "".to_owned();
    // Cheaty way out
    //let waypoints_simple = "rvbgyo";

    let waypoints = "roygbv";
    let first = waypoints.chars().next().unwrap();
    let mut waypoints_modified = waypoints.chars().rev().collect::<String>();
    waypoints_modified.remove(waypoints_modified.len() - 1);
    waypoints_modified.insert(0, first);

    for c in waypoints_modified.chars() {
        let amount = program.chars().filter(|&n| n == c).count();
        modified_program.extend(std::iter::repeat_n(c, amount));
    }
    wroom_robot(&modified_program)
}
