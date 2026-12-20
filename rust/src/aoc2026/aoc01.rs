// SPDX-License-Identifier: Unlicense

//! Advent of Code 2026, day 1.

use std::{cmp::Reverse, collections::HashMap};

type Id = u32;

fn solution1(ids: &[Id]) -> Id {
    let mut counts = HashMap::<Id, usize>::new();
    for id in ids {
        *counts.entry(*id).or_insert(0) += 1;
    }
    let mut counts: Vec<(Id, usize)> = counts.into_iter().collect();
    counts.sort_by_key(|entry2| Reverse(entry2.1));
    counts.iter().take(3).map(|(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input_file_path;
    use std::{
        fs::File,
        io::{BufRead, BufReader},
    };

    #[test]
    fn test_example1() {
        let ids = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        assert_eq!(solution1(&ids), 186276);
    }

    #[test]
    fn test_solution1() {
        let input_file = File::open(input_file_path(2026, 1, 1)).unwrap();
        let ids: Vec<Id> = BufReader::new(input_file)
            .lines()
            .map(|line| line.unwrap().parse().unwrap())
            .collect();
        assert_eq!(solution1(&ids), 43206436);
    }
}
