// SPDX-License-Identifier: Unlicense

//! Advent of Code.

#![allow(dead_code)]

mod aoc2026;

use std::path::PathBuf;

const INPUT_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../input");

pub fn input_file_path(year: u16, day: u8, n: u8) -> PathBuf {
    PathBuf::from(INPUT_DIR).join(format!("{year}/{day:02}/input{n}.txt"))
}
