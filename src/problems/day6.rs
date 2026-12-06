use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
};

pub fn part1() -> i32 {
    let file = File::open("./src/inputs/06").unwrap();
    let reader = BufReader::new(file);

    let inputs: Vec<String> = reader.lines().flatten().collect();
    let mut connections: HashMap<i32, Vec<i32>> = HashMap::new();

    for s in &inputs {
        let (id, r) = s.split_once('-').unwrap();
        let comma: Vec<&str> = r.split(',').collect();

        for c in &comma {
            connections
                .entry(id.parse::<i32>().unwrap())
                .or_default()
                .push(c.parse::<i32>().unwrap());
            connections
                .entry(c.parse::<i32>().unwrap())
                .or_default()
                .push(id.parse::<i32>().unwrap());
        }
    }

    let sides: Vec<i32> = connections
        .iter()
        .filter(|(_, v)| v.len() == 3)
        .map(|(k, _)| *k)
        .collect();

    let angles: Vec<i32> = connections
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    let grid_size = sides.len() / 4 + 2;
    let mut grid = vec![vec![0; grid_size]; grid_size];

    grid[0][0] = angles[0];

    let mut already_positioned = Vec::new();
    already_positioned.push(angles[0]);

    let mut i = 0;
    let mut j = 0;
    let mut side = 0;

    'prim: loop {
        let val = connections.get(&grid[i][j]).unwrap();

        if val.len() == 2 {
            side += 1;
        }

        for v in val {
            if already_positioned.len() == 4 * (grid_size - 1) {
                break 'prim;
            }

            if already_positioned.contains(v) || connections.get(v).unwrap().len() == 4 {
                continue;
            }

            match side {
                1 => j += 1,
                2 => i += 1,
                3 => j -= 1,
                4 => i -= 1,
                _ => panic!(),
            }

            already_positioned.push(*v);
            grid[i][j] = *v;
            break;
        }
    }

    for i in 0..grid_size {
        for j in 0..grid_size {
            if grid[i][j] != 0 {
                continue;
            }

            let above: HashSet<i32> = connections
                .get(&grid[i - 1][j])
                .unwrap()
                .iter()
                .copied()
                .collect();
            let left: HashSet<i32> = connections
                .get(&grid[i][j - 1])
                .unwrap()
                .iter()
                .copied()
                .collect();

            let common: Vec<i32> = above.intersection(&left).copied().collect();

            for c in common {
                if !already_positioned.contains(&c) {
                    already_positioned.push(c);
                    grid[i][j] = c;
                }
            }
        }
    }

    grid[grid_size / 2][grid_size / 2]
}

pub fn part2() -> (isize, isize) {
    let file = File::open("./src/inputs/06").unwrap();
    let reader = BufReader::new(file);

    let inputs: Vec<String> = reader.lines().flatten().collect();
    let mut connections: HashMap<i32, Vec<i32>> = HashMap::new();

    for s in &inputs {
        let (id, r) = s.split_once('-').unwrap();
        let comma: Vec<&str> = r.split(',').collect();

        for c in &comma {
            connections
                .entry(id.parse::<i32>().unwrap())
                .or_default()
                .push(c.parse::<i32>().unwrap());
            connections
                .entry(c.parse::<i32>().unwrap())
                .or_default()
                .push(id.parse::<i32>().unwrap());
        }
    }

    let sides: Vec<i32> = connections
        .iter()
        .filter(|(_, v)| v.len() == 3)
        .map(|(k, _)| *k)
        .collect();

    let angles: Vec<i32> = connections
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    let grid_size = sides.len() / 4 + 2;
    let mut grid = vec![vec![0; grid_size]; grid_size];

    grid[0][0] = angles[0];

    let mut already_positioned = Vec::new();
    already_positioned.push(angles[0]);

    let mut i = 0;
    let mut j = 0;
    let mut side = 0;

    'prim: loop {
        let val = connections.get(&grid[i][j]).unwrap();

        if val.len() == 2 {
            side += 1;
        }

        for v in val {
            if already_positioned.len() == 4 * (grid_size - 1) {
                break 'prim;
            }

            if already_positioned.contains(v) || connections.get(v).unwrap().len() == 4 {
                continue;
            }

            match side {
                1 => j += 1,
                2 => i += 1,
                3 => j -= 1,
                4 => i -= 1,
                _ => panic!(),
            }

            already_positioned.push(*v);
            grid[i][j] = *v;
            break;
        }
    }

    for i in 0..grid_size {
        for j in 0..grid_size {
            if grid[i][j] != 0 {
                continue;
            }

            let above: HashSet<i32> = connections
                .get(&grid[i - 1][j])
                .unwrap()
                .iter()
                .copied()
                .collect();
            let left: HashSet<i32> = connections
                .get(&grid[i][j - 1])
                .unwrap()
                .iter()
                .copied()
                .collect();

            let common: Vec<i32> = above.intersection(&left).copied().collect();

            for c in common {
                if !already_positioned.contains(&c) {
                    already_positioned.push(c);
                    grid[i][j] = c;
                }
            }
        }
    }

    let mut rotations = 0;
    let searched_light_coords;

    loop {
        if rotations == 4 {
            grid = mirror(&grid);
        }

        let light_one = grid
            .iter()
            .enumerate()
            .find_map(|(i, row)| row.iter().position(|&x| x == 1).map(|j| (i, j)))
            .unwrap();
        let light_two = grid
            .iter()
            .enumerate()
            .find_map(|(i, row)| row.iter().position(|&x| x == 2).map(|j| (i, j)))
            .unwrap();
        let light_three = grid
            .iter()
            .enumerate()
            .find_map(|(i, row)| row.iter().position(|&x| x == 3).map(|j| (i, j)))
            .unwrap();

        let offset_two = (
            light_two.0 as isize - light_one.0 as isize,
            light_two.1 as isize - light_one.1 as isize,
        );

        let offset_three = (
            light_three.0 as isize - light_one.0 as isize,
            light_three.1 as isize - light_one.1 as isize,
        );

        let one_in_coord = (47, 30);
        let two_in_coord = (one_in_coord.0 + offset_two.0, one_in_coord.1 + offset_two.1);
        let three_in_coord = (
            one_in_coord.0 + offset_three.0,
            one_in_coord.1 + offset_three.1,
        );

        if two_in_coord == (29, 59) && three_in_coord == (56, 35) {
            let searched_light = grid
                .iter()
                .enumerate()
                .find_map(|(i, row)| row.iter().position(|&x| x == 2026).map(|j| (i, j)))
                .unwrap();

            let searched_offset = (
                searched_light.0 as isize - light_one.0 as isize,
                searched_light.1 as isize - light_one.1 as isize,
            );

            searched_light_coords = (
                one_in_coord.0 + searched_offset.0,
                one_in_coord.1 + searched_offset.1,
            );

            break;
        }

        grid = rotate(&grid);
        rotations += 1;
    }

    searched_light_coords
}

fn rotate(m: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let n = m.len();
    let mut r = vec![vec![0; n]; n];
    for i in 0..n {
        for j in 0..n {
            r[j][n - 1 - i] = m[i][j];
        }
    }
    r
}

fn mirror(m: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    m.iter()
        .map(|r| r.iter().rev().copied().collect())
        .collect()
}
