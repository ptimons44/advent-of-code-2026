use anyhow::Result;
use std::ops::Sub;
use advent_of_code_2026::utils;

#[derive(Copy, Clone)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V
}
impl Sub for Waypoint {
    type Output = i32;
    fn sub(self, rhs: Self) -> i32 {
        self as i32 - rhs as i32
    }
}

fn solution(puzzle: &str) -> usize {
    let mut total_steps: usize = 0;
    let mut location = Waypoint::R;

    for c in puzzle.trim().chars() {
        let next = match c {
            'r' => Waypoint::R,
            'o' => Waypoint::O,
            'y' => Waypoint::Y,
            'g' => Waypoint::G,
            'b' => Waypoint::B,
            'v' => Waypoint::V,
            unexpected => panic!("unexpected character: {}", unexpected)
        };
        let steps = (next - location + 6) % 6;
        let steps = if steps == 0 {6} else {steps};
        total_steps += steps as usize;
        location = next;

    }
    total_steps
}

fn main() -> Result<()> {
    let input: String = utils::get_puzzle_input(2)?;
    println!("The part 1 solution is: {}", solution(&input));
    Ok(())
}