use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn part1() -> i32 {
    let file = File::open("./src/inputs/04").unwrap();
    let reader = BufReader::new(file);

    let inputs: Vec<Vec<char>> = reader
        .lines()
        .map(|l| l.unwrap().chars().collect())
        .collect();

    let mut total = 0;

    for line in inputs {
        'verify: for k in 1..=line.len() {
            let mut min_vec: Vec<Option<char>> = vec![None; k];

            for (i, c) in line.iter().enumerate() {
                if *c == '?' {
                    continue;
                }

                match min_vec[i % k] {
                    Some(v) if v == *c => {}
                    Some(_) => {
                        continue 'verify;
                    }
                    None => {
                        min_vec[i % k] = Some(*c);
                    }
                }
            }
            total += k;
            break;
        }
    }

    total as i32
}

pub fn part2() -> i32 {
    let file = File::open("./src/inputs/04").unwrap();
    let reader = BufReader::new(file);

    let inputs: Vec<char> = reader
        .lines()
        .flat_map(|l| l.unwrap().chars().collect::<Vec<char>>())
        .collect();

    let mut total = 0;

    'verify: for k in 1..=inputs.len() {
        let mut min_vec: Vec<Option<char>> = vec![None; k];

        for (i, c) in inputs.iter().enumerate() {
            if *c == '?' {
                continue;
            }

            match min_vec[i % k] {
                Some(v) if v == *c => {}
                Some(_) => {
                    continue 'verify;
                }
                None => {
                    min_vec[i % k] = Some(*c);
                }
            }
        }
        total = k;
        break;
    }

    total as i32
}
