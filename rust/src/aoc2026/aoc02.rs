// SPDX-License-Identifier: Unlicense

//! Advent of Code 2026, day 2.

const WAYPOINT_COUNT: usize = 6;

fn solution1(program: &[u8]) -> usize {
    let mut distance: usize = 0;
    let mut last_waypoint: usize = 0;
    for color in program {
        let waypoint = color_waypoint(*color);
        distance += if waypoint > last_waypoint {
            waypoint - last_waypoint
        } else {
            WAYPOINT_COUNT - last_waypoint + waypoint
        };
        last_waypoint = waypoint;
    }
    distance
}

fn color_waypoint(color: u8) -> usize {
    match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("unknown color: {color}"),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs::File,
        io::{BufReader, Read},
    };

    use super::*;
    use crate::input_file_path;

    fn input1_program() -> Vec<u8> {
        let file = File::open(input_file_path(2026, 2, 1)).unwrap();
        let mut program: Vec<u8> = Vec::new();
        BufReader::new(file).read_to_end(&mut program).unwrap();
        // Remove trailing new line
        program.remove(program.len() - 1);
        program
    }

    #[test]
    fn test_example1() {
        assert_eq!(solution1(b"obbvb"), 16);
    }

    #[test]
    fn test_solution1() {
        assert_eq!(solution1(&input1_program()), 3268);
    }
}
