
#![allow(unused_imports)]
use std::fs;

mod exo1;
mod exo2;
mod exo3;
mod exo4;
mod exo5;
mod exo6;
mod exo7;
mod exo8;
mod exo9;
mod exo10;
mod exo11;
mod exo12;

use crate::exo1::*;
use crate::exo2::*;
use crate::exo3::*;
use crate::exo4::*;
use crate::exo5::*;
use crate::exo6::*;
use crate::exo7::*;
use crate::exo8::*;
use crate::exo9::*;
use crate::exo10::*;
use crate::exo11::*;
use crate::exo12::*;
// use crate::exo13::*;

fn main() {
    let contents = fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let input_lines = exo11gold(lines(&contents));
    println!("{}", input_lines);
}

pub fn lines(contents: &str) -> Vec<&str> {
    contents
        .lines()
        // .filter(|line| line.contains(query))
        .collect()
}
