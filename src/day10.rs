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

pub(crate) fn day_10() {
    let file = File::open("input/input_day_10.txt").expect("Cannot open input.txt");
    let reader = BufReader::new(file);
    let all_lines = reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .expect("Failed to read lines");

    let mut total_part_1 = 0;
    let mut total_part_2 = 0;

    let re_for_goal = Regex::new(r"\[[.#]+\]").unwrap();
    let re_for_switches = Regex::new(r"\([0-9]+(,[0-9]+)*\)").unwrap();
    let re_for_goal_p2 = Regex::new(r"\{[0-9]+(,[0-9]+)*\}").unwrap();
    let mut goals = Vec::new();
    let mut switches = Vec::<Vec<Vec<bool>>>::new();
    let mut switches_p2 = Vec::<Vec<Vec<i32>>>::new();
    let mut goals_p2 = Vec::<Vec<i32>>::new();

    for line in all_lines.iter() {
        let goal = re_for_goal.captures(&line).unwrap();
        goals.push(
            goal[0]
                .chars()
                .filter_map(|c| match c {
                    '.' => Some(false),
                    '#' => Some(true),
                    _ => None,
                })
                .collect::<Vec<bool>>(),
        );
        let sw = re_for_switches.captures_iter(&line);
        let zero_switch = (0..goal[0].len()).map(|_| false).collect::<Vec<bool>>();

        let new_switches = sw
            .map(|s| {
                let mut new_switch = zero_switch.clone();
                s[0].chars()
                    .filter_map(|c| c.to_digit(10))
                    .for_each(|d| new_switch[d as usize] = true);
                new_switch
            })
            .collect::<Vec<Vec<bool>>>();

        switches.push(new_switches);

        let sw = re_for_switches.captures_iter(&line);

        let zero_switch = (0..goal[0].len()).map(|_| 0).collect::<Vec<i32>>();

        let new_switches = sw
            .map(|s| {
                let mut new_switch = zero_switch.clone();
                s[0].chars()
                    .filter_map(|c| c.to_digit(10))
                    .for_each(|d| new_switch[d as usize] = 1);
                new_switch
            })
            .collect::<Vec<Vec<i32>>>();

        switches_p2.push(new_switches);

        let goal_p2 = re_for_goal_p2.captures(&line).unwrap();

        goals_p2.push(
            goal_p2[0][1..goal_p2[0].len() - 1]
                .split(',')
                .map(|s| s.parse::<i32>().unwrap())
                .collect(),
        );
    }

    // part 1

    for (index_goal, goal) in goals.iter().enumerate() {
        let mut table: HashMap<Vec<bool>, usize> = HashMap::new();
        table.insert((0..goal.len()).map(|_| false).collect(), 0);
        for index_switch in 0..switches[index_goal].len() {
            let mut new_table: HashMap<Vec<bool>, usize> = HashMap::new();
            for (machine_state, used_switches) in table.iter() {
                // first option: do not use current switch
                new_table
                    .entry(machine_state.clone())
                    .and_modify(|x| *x = min(*x, *used_switches))
                    .or_insert(*used_switches);
                // seconds option: use the current switch
                let new_machine_state = machine_state
                    .iter()
                    .enumerate()
                    .map(|(i, x)| x ^ switches[index_goal][index_switch][i])
                    .collect::<Vec<bool>>();
                new_table
                    .entry(new_machine_state)
                    .and_modify(|x| *x = min(*x, *used_switches + 1))
                    .or_insert(*used_switches + 1);
            }
            table = new_table;
        }
        total_part_1 += *table.get(goal).unwrap()
    }

    for (index_goal, goal) in goals_p2.iter().enumerate() {
        let mut table: HashMap<Vec<i32>, Option<i32>> = HashMap::new();
        let new_num = compute_min_switches(goal.clone(), &switches[index_goal], &mut table);
        println!("NEW GOAL: {:?}", new_num);
        total_part_2 += new_num.unwrap();
    }

    println!("total part 1: {}", total_part_1);
    println!("total part 2: {}", total_part_2);
}

fn compute_min_switches(
    goal: Vec<i32>,
    switches: &Vec<Vec<bool>>,
    table: &mut HashMap<Vec<i32>, Option<i32>>,
) -> Option<i32> {
    if let Some(cached) = table.get(&goal) {
        return *cached;
    }

    if goal.iter().any(|&x| x < 0) {
        // println!("{:?} Negative goal encountered", goal);
        return None;
    }

    if goal.iter().sum::<i32>() == 0 {
        // println!("{:?} End of recursion, goal is zero", goal);
        return Some(0);
    }

    let goal_mod_2 = goal.iter().map(|x| x % 2 == 1).collect::<Vec<bool>>();
    // now determine (using part 1 ideas) how often a switch is used (possibly) modulo 2
    if let Some(possibilities) = compute_poss_num_switches_modulo_2(goal_mod_2.clone(), switches) {
        let mut min_found = i32::MAX;
        let no_switch = (0..goal.len()).map(|_| false).collect::<Vec<bool>>();

        for pos in possibilities {
            let used_switches_mod_2 = pos.iter().map(|x| if *x { 1 } else { 0 }).sum::<i32>();
            let result_found_switches = pos
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    if *x {
                        switches[i].clone()
                    } else {
                        no_switch.clone()
                    }
                })
                .fold(
                    (0..goal.len()).map(|_| 0).collect::<Vec<i32>>(),
                    |old, new| {
                        old.iter()
                            .zip(new.iter())
                            .map(|(a, b)| *a + if *b { 1 } else { 0 })
                            .collect()
                    },
                );
            let new_goal = goal
                .iter()
                .zip(result_found_switches.iter())
                .map(|(g, m)| (g - m) / 2)
                .collect::<Vec<i32>>();
            if let Some(num) = compute_min_switches(new_goal.clone(), switches, table) {
                min_found = min(min_found, num * 2 + used_switches_mod_2);
            }
        }
        if min_found < i32::MAX {
            table.insert(goal, Some(min_found));
            return Some(min_found);
        }
    }
    table.insert(goal, None);
    None
}

fn compute_poss_num_switches_modulo_2(
    goal: Vec<bool>,
    switches: &Vec<Vec<bool>>,
) -> Option<Vec<Vec<bool>>> {
    let mut table: HashMap<Vec<bool>, Vec<Vec<bool>>> = HashMap::new();
    table.insert(
        (0..goal.len()).map(|_| false).collect(),
        vec![(0..switches.len()).map(|_| false).collect()],
    );
    for index_switch in 0..switches.len() {
        let mut new_table: HashMap<Vec<bool>, Vec<Vec<bool>>> = HashMap::new();
        for (machine_state, vec_used_switches) in table.iter() {
            // first option: do not use current switch
            new_table
                .entry(machine_state.clone())
                .and_modify(|x| x.append(&mut vec_used_switches.clone()))
                .or_insert(vec_used_switches.clone());
            // seconds option: use the current switch
            let used_switch_vec = (0..switches.len())
                .map(|i| if i == index_switch { true } else { false })
                .collect::<Vec<bool>>();
            let new_machine_state = machine_state
                .iter()
                .enumerate()
                .map(|(i, x)| x ^ switches[index_switch][i])
                .collect::<Vec<bool>>();
            new_table
                .entry(new_machine_state)
                .and_modify(|x| {
                    x.append(
                        &mut vec_used_switches
                            .iter()
                            .map(|u| {
                                u.iter()
                                    .zip(used_switch_vec.iter())
                                    .map(|(a, b)| a ^ b)
                                    .collect()
                            })
                            .collect(),
                    )
                })
                .or_insert(
                    vec_used_switches
                        .iter()
                        .map(|u| {
                            u.iter()
                                .zip(used_switch_vec.iter())
                                .map(|(a, b)| a ^ b)
                                .collect()
                        })
                        .collect(),
                );
        }
        table = new_table;
    }

    let results = table.get(&goal).cloned();
    // println!("{:?} Results: {:?}", goal, results);
    results
}
