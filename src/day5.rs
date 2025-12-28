use std::cmp::Ordering;
use std::cmp::{max, min};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::ops::Range;

type TableKey = (i64, usize, String);

pub(crate) fn day_5() {
    let file = File::open("input/input_day_05.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    let mut fresh_ranges = Vec::<Range<i64>>::new();

    for line in reader.lines() {
        if let Ok(line) = line {
            if line.as_str().contains('-') {
                // part of fresh ranges
                let (l, r) = line.as_str().split_once('-').expect("- is part of string");
                let (l, r): (i64, i64) = (l.parse().unwrap(), r.parse().unwrap());
                fresh_ranges.push(l..r + 1);
            } else {
                let mut fresh = false;
                let ingredient: Result<i64, _> = line.parse();
                if let Ok(ingredient) = ingredient {
                    for range in fresh_ranges.iter() {
                        if range.contains(&ingredient) {
                            fresh = true;
                            break;
                        }
                    }
                };
                if fresh {
                    total_part_1 += 1;
                }
            }
        }
    }

    // part 2

    fresh_ranges.sort_by(|a, b| a.start.cmp(&b.start));
    let mut combined_fresh_ranges = RangesCombined {
        combined_ranges: Vec::new(),
    };
    for range in fresh_ranges {
        println!("Ranges found before merging: {:?}", range);
        combined_fresh_ranges.add_range(range);
    }

    for range in combined_fresh_ranges.combined_ranges {
        println!("{:?}", range);
        total_part_2 += range.end - range.start;
    }

    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}

struct RangesCombined {
    combined_ranges: Vec<Range<i64>>,
}

impl RangesCombined {
    /// assumption: start of new_range is >= start of any range already in RangesCombined.
    fn add_range(&mut self, new_range: Range<i64>) {
        // assert!(&new_range.start >= self.combined_ranges.first().unwrap_or(0 as i64..0)).start();
        // if not yet inserted, insert at end
        for (i, r_start) in self.combined_ranges.iter().enumerate() {
            if new_range.start <= r_start.end {
                // we have found where to put the new range
                // now determine until where we have to insert this

                for (j, r_end) in self.combined_ranges.iter().enumerate() {
                    if new_range.end < r_end.start {
                        let replace_with = min(new_range.start, r_start.start)
                            ..max(new_range.end, self.combined_ranges[j - 1].end);
                        self.combined_ranges
                            .splice(i..j, [replace_with].into_iter());
                        return;
                    }
                }
                // if not found
                let replace_with = min(new_range.start, r_start.start)
                    ..max(
                        new_range.end,
                        self.combined_ranges[self.combined_ranges.len() - 1].end,
                    );
                self.combined_ranges.splice(i.., [replace_with].into_iter());
                return;
            }
        }
        self.combined_ranges.push(new_range);
    }
}
