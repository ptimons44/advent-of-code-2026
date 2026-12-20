use std::fs;
use anyhow::Result;

pub fn get_puzzle_input(day: usize) -> Result<String> {
    let path = format!("puzzle-inputs/day_{:02}.txt", day);
    let contents = fs::read_to_string(path)?;
    Ok(contents)
}