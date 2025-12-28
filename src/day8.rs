use core::{num, panic};
use regex::Regex;
use std::cmp::Ordering;
use std::cmp::{max, min};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::hash::Hash;
use std::io::{BufRead, BufReader, Read};
use std::iter::{self, Peekable};
use std::ops::Range;

pub(crate) fn day_8() {
    let file = File::open("input/input_day_08.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);
    let all_lines = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .expect("Failed to read lines");

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    let mut boxes = Vec::<(f64, f64, f64)>::new();

    for line in all_lines {
        let re = Regex::new(r"[0-9]+").expect("Could not parse regular expression");
        let mut numbers = re
            .find_iter(line.as_str())
            .map(|x| x.as_str().parse::<f64>().expect("Could not parse integer"));
        boxes.push((
            numbers.next().unwrap(),
            numbers.next().unwrap(),
            numbers.next().unwrap(),
        ));
    }

    let mut distances = HashMap::<(usize, usize), f64>::new();
    // compute all distances
    for i in 0..boxes.len() {
        for j in (i + 1)..boxes.len() {
            distances.insert((i, j), compute_distance(boxes[i], boxes[j]));
        }
    }

    let mut circuits = (0..boxes.len())
        .into_iter()
        .map(|x| HashSet::from([x]))
        .collect::<Vec<_>>();

    let mut min_distances = distances.iter().collect::<Vec<_>>();
    min_distances.sort_by(|(_, a), (_, b)| a.partial_cmp(&b).unwrap_or(Ordering::Equal));

    for i in 0..1000 {
        let ((i1, i2), _) = min_distances[i];
        let mut new_circuits = Vec::new();
        let mut new_combined = HashSet::new();
        for c in circuits.iter() {
            if c.contains(i1) || c.contains(i2) {
                for value in c.iter() {
                    new_combined.insert(value.clone());
                }
            } else {
                new_circuits.push(c.clone());
            }
        }
        new_circuits.push(new_combined);
        circuits = new_circuits.clone();
        // println!("{:?}", circuits);
    }

    circuits.sort_by(|a, b| b.len().cmp(&a.len()));
    total_part_1 = 1;
    for i in 0..3 {
        total_part_1 *= circuits[i].len();
    }

    // part 2
    let mut circuits = (0..boxes.len())
        .into_iter()
        .map(|x| HashSet::from([x]))
        .collect::<Vec<_>>();

    let mut min_distances = distances.iter().collect::<Vec<_>>();
    min_distances.sort_by(|(_, a), (_, b)| a.partial_cmp(&b).unwrap_or(Ordering::Equal));

    for i in 0..min_distances.len() {
        let ((i1, i2), _) = min_distances[i];
        let mut new_circuits = Vec::new();
        let mut new_combined = HashSet::new();
        for c in circuits.iter() {
            if c.contains(i1) || c.contains(i2) {
                for value in c.iter() {
                    new_combined.insert(value.clone());
                }
            } else {
                new_circuits.push(c.clone());
            }
        }
        new_circuits.push(new_combined);
        circuits = new_circuits.clone();
        if circuits.len() == 1 {
            println!("{}, {}", boxes[*i1].0, boxes[*i2].0);
            return;
        }
        // println!("{:?}", circuits);
    }

    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}

fn compute_distance(box_1: (f64, f64, f64), box_2: (f64, f64, f64)) -> f64 {
    let (x1, y1, z1) = box_1;
    let (x2, y2, z2) = box_2;
    ((x2 - x1).abs().powi(2) + (y2 - y1).abs().powi(2) + (z2 - z1).abs().powi(2)).sqrt()
}
