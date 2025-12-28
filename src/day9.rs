use core::{num, panic};
use itertools::Itertools;
use regex::Regex;
use std::cmp::Ordering;
use std::cmp::{max, min};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::hash::Hash;
use std::io::{BufRead, BufReader, Read};
use std::iter::{self, Peekable};
use std::ops::Range;

pub(crate) fn day_9() {
    let file = File::open("input/input_day_09.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);
    let all_lines = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .expect("Failed to read lines");

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    let mut red_lights = Vec::<(i64, i64)>::new();

    for line in all_lines.iter() {
        let (x_str, y_str) = line.split_once(',').unwrap();
        let (x, y) = (x_str.parse::<i64>().unwrap(), y_str.parse::<i64>().unwrap());
        red_lights.push((x, y));
    }

    // part 1
    let mut max_area = 0;
    for i in 0..red_lights.len() {
        for j in i..red_lights.len() {
            max_area = max(max_area, compute_area(red_lights[i], red_lights[j]));
        }
    }
    total_part_1 = max_area;

    // part 2
    // first construct all the lines
    let crossing_lines = red_lights
        .iter()
        .copied()
        .circular_tuple_windows::<((i64, i64), (i64, i64))>()
        .collect::<Vec<_>>();

    let mut max_area = 0;
    for i in 0..red_lights.len() {
        for j in i..red_lights.len() {
            if crossing_lines
                .iter()
                .all(|&(l1, l2)| !crosses(red_lights[i], red_lights[j], l1, l2))
            {
                max_area = max(max_area, compute_area(red_lights[i], red_lights[j]));
            }
        }
    }

    total_part_2 = max_area;

    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}

fn compute_area(light_1: (i64, i64), light_2: (i64, i64)) -> i64 {
    let (x1, y1) = light_1;
    let (x2, y2) = light_2;
    ((x2 - x1).abs() + 1) * ((y2 - y1).abs() + 1)
}

fn crosses(
    light_1: (i64, i64),
    light_2: (i64, i64),
    light_3: (i64, i64),
    light_4: (i64, i64),
) -> bool {
    let x_range = min(light_1.0, light_2.0)..=max(light_1.0, light_2.0);
    let y_range = min(light_1.1, light_2.1)..=max(light_1.1, light_2.1);

    if light_3.0 == light_4.0 {
        // x is constant, y is variable of the crossing line
        if (x_range.start() + 1..*x_range.end()).contains(&light_3.0) {
            let line_y_range = min(light_3.1, light_4.1)..=max(light_3.1, light_4.1);
            if line_y_range.end() <= y_range.start() || line_y_range.start() >= y_range.end() {
                false
            } else {
                true
            }
        } else {
            false
        }
        // if it does not, the line does not intersect the rectangle
    } else if light_3.1 == light_4.1 {
        // y is constant, x is variable of the crossing line
        if (y_range.start() + 1..*y_range.end()).contains(&light_3.1) {
            let line_x_range = min(light_3.0, light_4.0)..=max(light_3.0, light_4.0);
            if line_x_range.end() <= x_range.start() || line_x_range.start() >= x_range.end() {
                false
            } else {
                true
            }
        } else {
            false
        }
    } else {
        println!("line not on a horizontal or vertical line");
        false
    }
}
