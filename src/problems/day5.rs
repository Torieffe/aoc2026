use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn part1() -> u64 {
    let file = File::open("./src/inputs/05").unwrap();
    let reader = BufReader::new(file);

    let buttons = reader
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .replace(&['[', ']'], "");

    let buttons: Vec<&str> = buttons.split(' ').collect();
    let mut results: Vec<String> = Vec::new();

    for button in &buttons {
        let mut starting_value = "0".to_string();

        starting_value = calculate_number(starting_value, button);
        results.push(starting_value.clone());

        for second_button in &buttons {
            let second_press = calculate_number(starting_value.clone(), *second_button);
            results.push(second_press.clone());

            for third_button in &buttons {
                let third_press = calculate_number(second_press.clone(), *third_button);
                results.push(third_press.clone());
            }
        }
    }

    results.sort();
    results.dedup();

    results.iter().map(|n| n.parse::<u64>().unwrap()).sum()
}

pub fn part2() -> u64 {
    let file = File::open("./src/inputs/05").unwrap();
    let reader = BufReader::new(file);

    let buttons = reader
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .replace(&['[', ']'], "");

    let buttons: Vec<&str> = buttons.split(' ').collect();
    let mut results: Vec<String> = Vec::new();

    results.push("0".to_string());

    let mut i = 0;
    while i < results.len() {
        let v = results[i].clone();
        for button in &buttons {
            let tmp = calculate_number(v.clone(), button);
            if !results.contains(&tmp) && tmp.len() <= 4 {
                results.push(tmp);
            }
        }
        i += 1;
    }

    results.iter().map(|n| n.parse::<u64>().unwrap()).sum()
}

fn calculate_number(mut starting_value: String, button: &str) -> String {
    match button {
        "9" => {
            if starting_value == "0" {
                button.to_string()
            } else {
                starting_value.push_str(button);
                starting_value
            }
        }
        "2" => {
            if starting_value == "0" {
                button.to_string()
            } else {
                starting_value.push_str(button);
                starting_value
            }
        }
        "*9" => {
            let mul = starting_value.parse::<u64>().unwrap() * 9;
            mul.to_string()
        }
        "*5" => {
            let mul = starting_value.parse::<u64>().unwrap() * 5;
            mul.to_string()
        }
        "/2" => {
            let div = starting_value.parse::<u64>().unwrap() / 2;
            div.to_string()
        }
        "1->9" => starting_value.replace('1', "9"),
        "0->3" => starting_value.replace('0', "3"),
        "oct" => format!("{:o}", starting_value.parse::<u64>().unwrap()),
        "bksp" => {
            if starting_value.len() == 1 {
                "0".to_string()
            } else {
                starting_value.pop();
                starting_value
            }
        }
        _ => panic!(),
    }
}
