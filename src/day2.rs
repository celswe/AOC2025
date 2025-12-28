use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::Range;

pub(crate) fn day_2() {
    let file = File::open("input/input_day_02.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    let s = reader.lines().next().unwrap().unwrap();
    let splits = s.as_str().split(',');
    for split in splits {
        let (l, r) = split.split_once('-').unwrap();
        println!("{},{}", l, r);
        let r_1: Range<u64> = Range {
            start: l.parse().unwrap(),
            end: r.parse::<u64>().unwrap() + 1,
        };
        total_part_1 += &r_1.filter(|i| is_invalid_part_1(i)).sum::<u64>();
        let r_2: Range<u64> = Range {
            start: l.parse().unwrap(),
            end: r.parse::<u64>().unwrap() + 1,
        };

        total_part_2 += &r_2.filter(|i| is_invalid_part_2(i)).sum::<u64>();
    }
    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}

fn is_invalid_part_1(i: &u64) -> bool {
    let i_str = i.to_string();
    let num_digits = i_str.len();
    if num_digits % 2 == 0 {
        let split_index = num_digits / 2;
        let left = &i_str[0..split_index];
        let right = &i_str[split_index..];
        if left.eq(right) { true } else { false }
    } else {
        false
    }
}

fn is_invalid_part_2(i: &u64) -> bool {
    // println!("{}",i);
    let i_str = i.to_string();
    let num_digits = i_str.len();
    for split_length in 1..(num_digits / 2) + 1 {
        // println!("{},{}",split_length,i_str);
        if num_digits % split_length == 0 {
            // println!("Splitting for length {}",split_length);
            let first_split = &i_str[..split_length];
            if (1..num_digits / split_length).all(|s| {
                // println!("{}",&i_str[s * split_length..(s + 1) * split_length]);
                i_str[s * split_length..(s + 1) * split_length].eq(first_split)
            }) {
                // println!("found a split!");
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use crate::day2;
    use crate::day2::is_invalid_part_1;
    use crate::day2::is_invalid_part_2;

    #[test]
    fn test_is_invalid_part_1() {
        assert_eq!(is_invalid_part_1(&12), false);
        assert_eq!(is_invalid_part_1(&111), false);
        assert_eq!(is_invalid_part_1(&2222), true);
    }

    #[test]
    fn test_is_invalid_part_2() {
        assert_eq!(is_invalid_part_2(&12), false);
        assert_eq!(is_invalid_part_2(&111), true);
        assert_eq!(is_invalid_part_2(&2222), true);
        assert_eq!(is_invalid_part_2(&123), false);
        assert_eq!(is_invalid_part_2(&1188511885), true);
        assert_eq!(is_invalid_part_2(&2121212121), true);
    }
}
