use std::cmp::Ordering;
use std::cmp::{max, min};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};

type TableKey = (i32, usize, String);

pub(crate) fn day_4() {
    let file = File::open("input/input_day_04.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    let mut lines: Vec<_> = reader.lines().filter_map(|s| s.ok()).collect();

    // part 1
    for (index_line, line) in lines.iter().enumerate() {
        let index_line: usize = index_line;
        let line: &String = line;
        for index_column in 0..line.len() {
            if line.chars().nth(index_column).eq(&Some('@')) {
                let num_nb = count_num_nb(&lines, line, index_line, index_column);

                if num_nb <= 4 {
                    total_part_1 += 1;
                }
            }
        }
    }

    // part 2
    let mut new_found = true;
    let num_lines = lines.len();
    let num_columns = lines[0].len();
    while new_found {
        println!("{:?}", lines);
        new_found = false;
        for index_line in 0..num_lines {
            let index_line: usize = index_line;
            for index_column in 0..num_columns {
                let line: &String = &lines[index_line];
                if line.chars().nth(index_column).eq(&Some('@')) {
                    let num_nb = count_num_nb(&lines, line, index_line, index_column);

                    if num_nb <= 4 {
                        // count number removed
                        total_part_2 -= 1;
                        // ensure new loop
                        new_found = true;
                        // remove the roll
                        let mut mutline = line.clone();
                        mutline.replace_range(index_column..index_column + 1, ".");
                        lines[index_line] = mutline;
                    }
                }
            }
        }
    }

    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}

fn count_num_nb(lines: &Vec<String>, line: &String, index_line: usize, index_column: usize) -> i32 {
    let mut num_nb = 0;
    for nb_i_line in max(index_line as i32 - 1, 0) as usize..=min(index_line + 1, lines.len() - 1) {
        for nb_i_column in
            max(index_column as i32 - 1, 0) as usize..=min(index_column + 1, line.len() - 1)
        {
            num_nb += if lines[nb_i_line].chars().nth(nb_i_column).eq(&Some('@')) {
                1
            } else {
                0
            };
        }
    }
    num_nb
}
