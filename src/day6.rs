use std::fs::File;
use std::io::{BufRead, BufReader};

pub(crate) fn day_6() {
    let file = File::open("input/input_day_06.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);
    let all_lines = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .expect("Failed to read lines");

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    let mut numbers = Vec::<Vec<i64>>::new();
    let mut work: Vec<String> = Vec::<String>::new();

    for line in all_lines.iter() {
        if line.as_str().contains('+') {
            // part of sums / times
            let splits: Vec<String> = line
                .split_whitespace()
                .map(|s| s.trim().to_string())
                .collect();
            work = splits;
        } else {
            // part of the numbers
            let splits: Vec<i64> = line
                .split_whitespace()
                .map(|s| s.trim().parse::<i64>().expect("uhohhhh"))
                .collect();
            numbers.push(splits);
        };
    }

    // part 1
    for i in 0..numbers[0].len() {
        total_part_1 += match work[i].as_str() {
            "*" => {
                let mut total = 1 as i64;
                for j in 0..numbers.len() {
                    total = total * numbers[j][i];
                }
                total
            }
            "+" => {
                let mut total = 0 as i64;
                for j in 0..numbers.len() {
                    total = total + numbers[j][i];
                }
                total
            }
            _ => {
                panic!("Unexpected operator {}", work[i])
            }
        }
    }

    // part 2

    let last_line = all_lines.last().expect("No lines found");

    // part of sums / times
    let indices = last_line
        .as_str()
        .chars()
        .enumerate()
        .filter_map(|(i, c)| match c {
            '*' => Some((i, c)),
            '+' => Some((i, c)),
            _ => None,
        })
        .collect::<Vec<_>>();

    let mut num_per_column = vec![0 as i64; last_line.len()];

    for line in all_lines {
        for (column, c) in line.char_indices() {
            if let Some(n) = c.to_digit(10) {
                num_per_column[column] = num_per_column[column] * 10 + n as i64;
            }
        }
    }

    println!("{:?}", num_per_column);

    let mut indices_peekable = indices.iter().peekable();

    while let Some((start_range, operation)) = indices_peekable.next() {
        let r = if let Some((end_range, _)) = indices_peekable.peek() {
            start_range.clone()..end_range - 1.clone()
        } else {
            start_range.clone()..num_per_column.len()
        };
        match operation {
            '+' => {
                let mut subtotal = 0;
                for column in r {
                    subtotal += num_per_column[column];
                }
                total_part_2 += subtotal;
            }
            '*' => {
                let mut subtotal = 1;
                for column in r {
                    subtotal *= num_per_column[column];
                }
                total_part_2 += subtotal;
            }
            _ => panic!("Undefined operation"),
        }
    }

    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}
