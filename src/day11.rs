use core::{num, panic};
use itertools::Itertools;
use regex::Regex;
use std::cmp::Ordering;
use std::cmp::{max, min};
use std::collections::{BTreeSet, HashMap, HashSet};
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

    // create incidence graph
    let mut edges = HashMap::<&str, Vec<&str>>::new();
    let mut edges_inverse = HashMap::<&str, Vec<&str>>::new();
    for line in all_lines.iter() {
        let mut line_splits_iter = line.split(':').into_iter();
        let from_vertex = line_splits_iter.next().unwrap();
        let to_vertices = line_splits_iter
            .next()
            .unwrap()
            .split(' ')
            .filter(|x| *x != "")
            .collect::<Vec<&str>>();
        edges.insert(from_vertex, to_vertices.clone());
        for to_vertex in to_vertices {
            edges_inverse
                .entry(to_vertex)
                .or_insert_with(Vec::new)
                .push(from_vertex);
        }
    }
    edges.insert("out", vec![]);

    // // part 1

    // let start = "you";
    // let ends = vec!["out"];
    // let all_paths = get_paths_table(&edges, start, ends);
    // println!("{:?}", all_paths);
    // let all_out_paths = all_paths
    //     .get("out")
    //     .unwrap();
    // for p in all_out_paths {
    //     println!("{:?}", p);
    //     total_part_1 += 1
    // }

    // println!("total part 1: {}", total_part_1);

    println!("PART 2");

    // part 2
    let start_p1 = "svr";
    let all_paths_p1 = get_paths_table(&edges, &edges_inverse, start_p1);

    let start_p2 = "dac";
    let all_paths_p2 = get_paths_table(&edges, &edges_inverse, start_p2);

    let start_p3 = "fft";
    let all_paths_p3 = get_paths_table(&edges, &edges_inverse, start_p3);

    // first total of svr -> dac -> fft -> out
    let svr_dac_fft_out_paths = all_paths_p1.get("dac").unwrap_or(&0)
        * all_paths_p2.get("fft").unwrap_or(&0)
        * all_paths_p3.get("out").unwrap_or(&0);

    // then total of svr -> fft -> dac -> out
    let svr_fft_dac_out_paths = all_paths_p1.get("fft").unwrap_or(&0)
        * all_paths_p3.get("dac").unwrap_or(&0)
        * all_paths_p2.get("out").unwrap_or(&0);

    total_part_2 += svr_dac_fft_out_paths + svr_fft_dac_out_paths;

    println!("total part 2: {}", total_part_2);
}

fn get_paths_table<'a>(
    edges: &HashMap<&'a str, Vec<&'a str>>,
    edges_inverse: &HashMap<&'a str, Vec<&'a str>>,
    start_vertex: &'a str,
) -> HashMap<&'a str, i64> {
    let mut neighbors_to_process = edges
        .iter()
        .map(|(x, _)| (x, edges_inverse.get(x).unwrap_or(&vec![]).len() as i64))
        .collect::<HashMap<_, _>>();
    let mut stack_to_process = BTreeSet::<&str>::new();
    let mut found_paths = HashMap::<&str, i64>::new();
    for (v, num_n) in neighbors_to_process.clone() {
        if num_n == 0 {
            stack_to_process.insert(v);
            found_paths.insert(v, 0);
        }
    }

    while !stack_to_process.is_empty() {
        // take any vertex on the to-process stack (any with all neighbors processed)
        let current_vtx = stack_to_process.pop_first().unwrap();

        if current_vtx.eq(start_vertex) {
            found_paths.insert(start_vertex, 1);
        } else {
            found_paths.insert(current_vtx, {
                edges_inverse
                    .get(current_vtx)
                    .unwrap_or(&vec![])
                    .iter()
                    .map(|neighb| *found_paths.get(neighb).unwrap())
                    .sum()
            });
        }

        edges
            .get(current_vtx)
            .take()
            .unwrap()
            .iter()
            .for_each(|neighb| {
                neighbors_to_process.get_mut(neighb);
                let num_to_proc = neighbors_to_process.get_mut(neighb).unwrap();
                *num_to_proc -= 1;
                if *num_to_proc == 0 {
                    stack_to_process.insert(neighb);
                }
            });
    }
    found_paths
}
