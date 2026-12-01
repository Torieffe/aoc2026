use std::{
    cmp::Reverse,
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

pub fn part1() -> i32 {
    let file = File::open("./src/inputs/01").unwrap();
    let reader = BufReader::new(file);
    let mut appearences: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let num: i32 = line.unwrap().parse().unwrap();
        *appearences.entry(num).or_insert(0) += 1;
    }

    let mut conteggi: Vec<(i32, i32)> = appearences.into_iter().collect();
    conteggi.sort_by_key(|&(_, count)| Reverse(count));

    let mut res = 1;

    for (num, _) in conteggi.iter().take(3) {
        res = res * num;
    }

    res
}

pub fn part2() -> i32 {
    let file = File::open("./src/inputs/01").unwrap();
    let reader = BufReader::new(file);
    let mut appearences: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let num: i32 = line.unwrap().parse().unwrap();
        *appearences.entry(num).or_insert(0) += 1;
    }

    let mut conteggi: Vec<(i32, i32)> = appearences.into_iter().collect();
    conteggi.sort_by_key(|&(_, count)| count);

    let mut res = 1;

    for (num, _) in conteggi.iter().take(3) {
        res = res * num;
    }

    res
}
