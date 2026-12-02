use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn part1() -> i32 {
    let file = File::open("./src/inputs/02").unwrap();
    let reader = BufReader::new(file);
    let mut distance = 0;
    let mut current_index = 0;

    let possible_tiles = ['r', 'o', 'y', 'g', 'b', 'v'];

    for line in reader.lines().next().unwrap().unwrap().chars() {
        let index = possible_tiles.iter().position(|&c| c == line).unwrap();

        if index > current_index {
            distance += index - current_index;
            current_index = index;
        } else if index == current_index {
            distance += 6;
        } else {
            distance += (6 - current_index) + index;
            current_index = index;
        }
    }

    distance as i32
}

pub fn part2() -> i32 {
    let file = File::open("./src/inputs/02").unwrap();
    let reader = BufReader::new(file);
    let mut distance = 0;
    let mut current_index = 0;

    let possible_tiles = ['r', 'o', 'y', 'g', 'b', 'v'];
    let ordered_tiles = ['r', 'v', 'b', 'g', 'y', 'o'];

    let instructions = reader.lines().next().unwrap().unwrap();
    let mut chars: Vec<char> = instructions.chars().collect();

    chars.sort_by_key(|c| ordered_tiles.iter().position(|o| o == c));

    for line in chars {
        let index = possible_tiles.iter().position(|&c| c == line).unwrap();

        if index > current_index {
            distance += index - current_index;
            current_index = index;
        } else if index == current_index {
            distance += 6;
        } else {
            distance += (6 - current_index) + index;
            current_index = index;
        }
    }

    distance as i32
}
