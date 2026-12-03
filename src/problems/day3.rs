use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn part1() -> i32 {
    let file = File::open("./src/inputs/03").unwrap();
    let reader = BufReader::new(file);
    let map: Vec<Vec<char>> = reader
        .lines()
        .map(|l| l.unwrap().chars().collect())
        .collect();
    let mut squares = 0;

    for (y, row) in map.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '.' {
                continue;
            }

            for i in x + 1..row.len() {
                if map[y][i] == '#' {
                    let dist = i - x;
                    if y + dist < map.len()
                        && map[y + dist][x] == '#'
                        && map[y + dist][x + dist] == '#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

pub fn part2() -> i32 {
    let file = File::open("./src/inputs/03").unwrap();
    let reader = BufReader::new(file);
    let map: Vec<Vec<char>> = reader
        .lines()
        .map(|l| l.unwrap().chars().collect())
        .collect();
    let mut squares = 0;

    for (y, row) in map.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == '.' {
                continue;
            }

            for (by, row_b) in map.iter().enumerate() {
                for (bx, &b) in row_b.iter().enumerate() {
                    if b == '#' {
                        let dist_x = bx as isize - x as isize;
                        let dist_y = by as isize - y as isize;

                        if dist_x <= 0 || dist_y < 0 {
                            continue;
                        }

                        if ((y as isize + dist_x) as usize) < map.len()
                            && ((x as isize - dist_y) as usize) < map.len()
                            && ((by as isize + dist_x) as usize) < map.len()
                            && ((bx as isize - dist_y) as usize) < map.len()
                            && map[(y as isize + dist_x) as usize][(x as isize - dist_y) as usize]
                                == '#'
                            && map[(by as isize + dist_x) as usize][(bx as isize - dist_y) as usize]
                                == '#'
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}
