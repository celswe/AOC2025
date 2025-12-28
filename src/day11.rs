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

pub(crate) fn day_11() {
    let file = File::open("input/input_day_11.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);
    let all_lines = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .expect("Failed to read lines");

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;
}
