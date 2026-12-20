// SPDX-License-Identifier: Unlicense

//! Advent of Code 2026, day 1.

use std::{cmp::Reverse, collections::HashMap};

type Id = u32;

fn solution1(ids: &[Id]) -> Id {
    let mut counts = id_counts(ids);
    counts.sort_by_key(|entry2| Reverse(entry2.1));
    counts.iter().take(3).map(|(id, _)| id).product()
}

fn solution2(ids: &[Id]) -> Id {
    let mut counts = id_counts(ids);
    counts.sort_by_key(|entry2| entry2.1);
    counts.iter().take(3).map(|(id, _)| id).product()
}

fn id_counts(ids: &[Id]) -> Vec<(Id, usize)> {
    let mut counts = HashMap::<Id, usize>::new();
    for id in ids {
        *counts.entry(*id).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input_file_path;
    use std::{
        fs::File,
        io::{BufRead, BufReader},
    };

    fn example_ids() -> Vec<Id> {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
    }

    fn input1_ids() -> Vec<Id> {
        let file = File::open(input_file_path(2026, 1, 1)).unwrap();
        BufReader::new(file)
            .lines()
            .map(|line| line.unwrap().parse().unwrap())
            .collect()
    }

    #[test]
    fn test_example1() {
        assert_eq!(solution1(&example_ids()), 186276);
    }

    #[test]
    fn test_solution1() {
        assert_eq!(solution1(&input1_ids()), 43206436);
    }

    #[test]
    fn test_example2() {
        assert_eq!(solution2(&example_ids()), 193050);
    }

    #[test]
    fn test_solution2() {
        assert_eq!(solution2(&input1_ids()), 69086280);
    }
}
