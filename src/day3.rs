use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};

type TableKey = (i32, usize, String);

pub(crate) fn day_3() {
    let file = File::open("input/input_day_03.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    for line in reader.lines() {
        let l = line.unwrap();
        let chars: Vec<char> = l.as_str().chars().collect();

        total_part_1 += compute_max_voltage_v2(&chars.as_slice(), 2, "".to_string());
        total_part_2 += compute_max_voltage_v2(&chars.as_slice(), 12, "".to_string());

        println!(
            "{} {}",
            l,
            compute_max_voltage_v2(&chars.as_slice(), 10, "".to_string())
        )
    }

    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}

fn compute_max_voltage_v2(chars: &[char], depth: i32, substr_so_far: String) -> i64 {
    if depth == 0 {
        return substr_so_far.as_str().parse::<i64>().unwrap();
    }

    let first_max_index = (0..=chars.len() - depth as usize)
        .max_by(|&a, &b| {
            let ord = &chars[a].cmp(&chars[b]);
            if let Ordering::Equal = ord {}
            if ord.eq(&Ordering::Equal) {
                b.cmp(&a)
            } else {
                *ord
            }
        })
        .unwrap();

    let new_digit = chars[first_max_index];
    let new_substring = format!("{}{}", substr_so_far, new_digit);
    println!("{:?} {} {}", chars, first_max_index, new_substring);

    compute_max_voltage_v2(&chars[first_max_index + 1..], depth - 1, new_substring)
}

#[cfg(test)]
mod tests {}
