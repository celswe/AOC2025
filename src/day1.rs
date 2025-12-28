use std::fs::File;
use std::io::{BufRead, BufReader};

pub(crate) fn day_1() {
    // ...existing code...

    // Read lines from a text file
    let file = File::open("input/input_day_01.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);

    let mut password_part_1 = 0;
    let mut password_part_2 = 0;
    let mut dial = 50;
    let mut new_dial;
    for line in reader.lines() {
        let line = line.expect("Could not read line");
        let direction: char = line.as_str().chars().next().expect("Empty line");
        let mut distance: i32 = line[1..].trim().parse().expect("Cannot parse distance");
        if direction == 'L' {
            distance = -distance;
        }

        new_dial = dial + distance;
        if distance != 0 {
            println!("dial: {}, new_dial: {}", dial, new_dial);
            // avoid that not moving at all counts
            if new_dial >= 100 {
                password_part_2 += new_dial / 100;
                println!("new_dial >= 100: {} ", new_dial);
                println!("password_part_2: {}", password_part_2);
            }
            if new_dial <= 0 {
                password_part_2 += (-new_dial) / 100 + 1;
                if dial == 0 {
                    password_part_2 -= 1;
                }
                println!("new_dial < 0: {} ", new_dial);
            }
            println!("password_part_2: {}", password_part_2);
        }

        // part 2
        while new_dial < 0 {
            new_dial += 100;
        }
        dial = new_dial % 100;
        // print!("{} ", dial);
        // part 1
        if dial == 0 {
            password_part_1 = password_part_1 + 1;
        }
    }
    println!("{}", password_part_1);
    println!("{}", password_part_2);

    // ...existing code...
}
