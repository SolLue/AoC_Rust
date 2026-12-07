use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

fn read_input(day: &str) -> String {
    let folder = fs::read_to_string("../../config.txt").expect("Something went wrong");
    let path = PathBuf::from(folder).join("2026").join(day);

    //println!("Looking for: {}", path.display());
    fs::read_to_string(&path).expect("could not read input")
}

#[rustfmt::skip]
fn main() {
    println!("2026 - Day Seven");

    let input = read_input("day_seven.txt");
    let input_vec: Vec<&str> = input.lines().collect();

    let mut id_coords: HashMap<String, Coordinate> = HashMap::new();
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();

    for line in input_vec {
        let string: Vec<&str> = line.split_whitespace().collect();
        let id = string[0];
        if line.contains("at") {
            let coords_vec: Vec<&str> = string[3].split(",").collect();
            let point: Coordinate = Coordinate {
                x: coords_vec[0].parse::<i64>().unwrap(),
                y: coords_vec[1].parse::<i64>().unwrap(),
            };
            id_coords.insert(id.to_string(), point);
        } else if line.contains("between") {
            let instruct = Instruction::Between {
                id: id.to_string(),
                a: string[3].to_string(),
                b: string[5].to_string(),
            };
            instructions.entry(id.to_string()).or_default().push(instruct.clone());
            instructions.entry(string[3].to_string()).or_default().push(instruct.clone());
            instructions.entry(string[5].to_string()).or_default().push(instruct);
        } else if line.contains("from") {   
            let distance_vec: Vec<&str> = string[2].split(',').collect();
            let instruct = Instruction::From {
                id: id.to_string(),
                distance_x: distance_vec[0].parse::<i64>().unwrap(),
                distance_y: distance_vec[1].parse::<i64>().unwrap(),
                base: string[4].to_string(),
            };
            instructions.entry(id.to_string()).or_default().push(instruct.clone());
            instructions.entry(string[4].to_string()).or_default().push(instruct);
        }
    }
    
    let (result_one_x, result_one_y): (i64, i64) = part_one(&mut id_coords, &instructions);
    println!("Day Seven, Part One: {},{}", result_one_x, result_one_y);

    let (result_two_x, result_two_y): (i64, i64) = part_two(&mut id_coords, &instructions);
    println!("Day Seven, Part Two: {},{}", result_two_x, result_two_y);
}

#[rustfmt::skip]
fn part_one(id_coords: &mut HashMap<String, Coordinate>, instructions: &HashMap<String, Vec<Instruction>>) -> (i64, i64) {
    let shovel = find_coordinates(id_coords, instructions, "SHOVEL").unwrap();
    (shovel.x, shovel.y)
}

#[rustfmt::skip]
fn part_two(id_coords: &mut HashMap<String, Coordinate>, instructions: &HashMap<String, Vec<Instruction>>) -> (i64, i64) {
    let x_marks_the_spot = find_coordinates(id_coords, instructions, "X").unwrap();
    (x_marks_the_spot.x, x_marks_the_spot.y)
}

#[rustfmt::skip]
fn find_coordinates(id_coords: &mut HashMap<String, Coordinate>, instructions: &HashMap<String, Vec<Instruction>>, goal: &str) -> Option<Coordinate> {
    let mut equations: Vec<Equation> = Vec::new();

    for (name, point) in id_coords.iter() {
        equations.push(Equation {
            terms: HashMap::from([(name.clone(), 1)]),
            x: -point.x,
            y: -point.y,
        });
    }

    for (key, related) in instructions {
        for instruction in related {
            match instruction {
                Instruction::From { id, distance_x, distance_y, base } if id == key => {
                    let mut terms: HashMap<String, i64> = HashMap::new();
                    *terms.entry(id.clone()).or_insert(0) += 1;
                    *terms.entry(base.clone()).or_insert(0) -= 1;
                    terms.retain(|_, c| *c != 0);
                    equations.push(Equation { terms, x: -distance_x, y: -distance_y });
                }
                Instruction::Between { id, a, b } if id == key => {
                    let mut terms: HashMap<String, i64> = HashMap::new();
                    *terms.entry(id.clone()).or_insert(0) += 2;
                    *terms.entry(a.clone()).or_insert(0) -= 1;
                    *terms.entry(b.clone()).or_insert(0) -= 1;
                    terms.retain(|_, c| *c != 0);
                    equations.push(Equation { terms, x: 0, y: 0 });
                }
                _ => {}
            }
        }
    }

    let mut used = vec![false; equations.len()];
    loop {
        if let Some(equation) = equations.iter().find(|e| {
            e.terms.len() == 1
                && e.terms.get(goal).is_some_and(|c| e.x % c == 0 && e.y % c == 0)
        }) {
            let c = equation.terms[goal];
            let point = Coordinate { x: -equation.x / c, y: -equation.y / c };
            id_coords.insert(goal.to_string(), point);
            return Some(point);
        }

        let mut count: HashMap<String, usize> = HashMap::new();
        for equation in &equations {
            for v in equation.terms.keys() {
                *count.entry(v.clone()).or_insert(0) += 1;
            }
        }

        let mut best: Option<(usize, usize, String)> = None;
        for i in 0..equations.len() {
            if !used[i] {
                for (v, c) in &equations[i].terms {
                    if c.abs() == 1 {
                        let cost = (equations[i].terms.len() - 1) * (count[v] - 1);
                        let better = match &best {
                            Some((best_cost, _, _)) => cost < *best_cost,
                            None => true,
                        };
                        if better {
                            best = Some((cost, i, v.clone()));
                        }
                    }
                }
            }
        }

        let (i, var) = match best {
            Some((_, i, v)) => (i, v),
            None => {
                for e in equations.iter().filter(|e| e.terms.contains_key(goal)) {
                    println!("{:?} x={} y={}", e.terms, e.x, e.y);
                }
                return None;
            }
        };
        used[i] = true;

        let pivot = equations[i].clone();
        let c = pivot.terms[&var];

        for (j, equation) in equations.iter_mut().enumerate() {
            if j != i && let Some(k) = equation.terms.remove(&var) {
                let f = k * c;
                for (v, pc) in &pivot.terms {
                    if *v != var {
                        *equation.terms.entry(v.clone()).or_insert(0) -= f * pc;
                    }
                }
                equation.x -= f * pivot.x;
                equation.y -= f * pivot.y;
                equation.terms.retain(|_, c| *c != 0);

                let mut g: i64 = 0;
                let mut numbers: Vec<i64> = equation.terms.values().map(|c| c.abs()).collect();
                numbers.push(equation.x.abs());
                numbers.push(equation.y.abs());
                for number in numbers {
                    let (mut p, mut q) = (g, number);
                    while q != 0 {
                        let t = p % q;
                        p = q;
                        q = t;
                    }
                    g = p;
                }
                if g > 1 {
                    for coefficient in equation.terms.values_mut() {
                        *coefficient /= g;
                    }
                    equation.x /= g;
                    equation.y /= g;
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Coordinate {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone)]
enum Instruction {
    From {
        id: String,
        distance_x: i64,
        distance_y: i64,
        base: String,
    },
    Between {
        id: String,
        a: String,
        b: String,
    },
}

#[derive(Clone)]
struct Equation {
    terms: HashMap<String, i64>,
    x: i64,
    y: i64,
}
