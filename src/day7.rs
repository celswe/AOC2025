use core::{num, panic};
use std::cmp::Ordering;
use std::cmp::{max, min};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::hash::Hash;
use std::io::{BufRead, BufReader, Read};
use std::iter::{self, Peekable};
use std::ops::Range;

pub(crate) fn day_7() {
    let file = File::open("input/input_day_07.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);
    let all_lines = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .expect("Failed to read lines");

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    let mut lines_iter = all_lines.iter();

    // first determine start
    let first_line = lines_iter.next();

    let mut indices_beams: HashMap<usize, i64> = HashMap::from([(
        first_line
            .expect("File should contain a first line.")
            .as_str()
            .find('S')
            .expect("Expected an 'S' somewhere in the first line."),
        1,
    )]);
    // .char_indices().filter_map(|(i,c)| match c{
    //     'S' => Some(i),
    //     _ => None
    // });

    for line in lines_iter {
        let mut new_indices = HashMap::new();
        for (i, t) in indices_beams.clone() {
            match line.as_str().chars().nth(i).expect("Index out of bounds") {
                '.' => {
                    *new_indices.entry(i).or_insert(0) += t;
                }
                '^' => {
                    total_part_1 += 1;
                    *new_indices.entry(i - 1).or_insert(0) += t;
                    *new_indices.entry(i + 1).or_insert(0) += t;
                }
                _ => panic!("Unexpected character"),
            }
        }
        indices_beams = new_indices;
    }

    for (_, t) in indices_beams {
        total_part_2 += t;
    }

    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}
