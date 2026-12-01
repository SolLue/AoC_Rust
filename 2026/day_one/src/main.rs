use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

fn main() {
    println!("2026 - Day One");

    let input = read_input("day_one.txt");
    let id_str: Vec<&str> = input.split_whitespace().collect();
    let id: Vec<u64> = id_str.iter().map(|s| s.parse().unwrap()).collect();

    let mut vec_sort: Vec<_> = count_ids(&id);

    let result_one = part_one(&mut vec_sort);
    println!("Day One, Part One: {}", result_one);

    let result_two = part_two(&mut vec_sort);
    println!("Day One, Part Two: {}", result_two);
}

fn count_ids(ids: &[u64]) -> Vec<(u64, usize)> {
    let mut ids_count = HashMap::new();
    for &i in ids {
        if !ids_count.contains_key(&i) {
            ids_count
                .entry(i)
                .or_insert_with(|| ids.iter().filter(|&n| *n == i).count());
        }
    }
    let vec_sort: Vec<_> = ids_count.into_iter().collect();
    vec_sort
}

fn part_one(vec_sort: &mut [(u64, usize)]) -> u64 {
    vec_sort.sort_by_key(|a| std::cmp::Reverse(a.1));
    vec_sort[0].0 * vec_sort[1].0 * vec_sort[2].0
}

fn part_two(vec_sort: &mut [(u64, usize)]) -> u64 {
    vec_sort.sort_by_key(|a| a.1);
    vec_sort[0].0 * vec_sort[1].0 * vec_sort[2].0
}
