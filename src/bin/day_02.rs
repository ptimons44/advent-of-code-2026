use anyhow::Result;
use std::ops::Sub;
use advent_of_code_2026::utils;

#[derive(Copy, Clone, Eq, PartialEq, PartialOrd, Ord, Debug)]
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
impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self> {
        Ok(match value {
            'r' => Waypoint::R,
            'o' => Waypoint::O,
            'y' => Waypoint::Y,
            'g' => Waypoint::G,
            'b' => Waypoint::B,
            'v' => Waypoint::V,
            unexpected => anyhow::bail!("unexpected character: {}", unexpected)
        }
    )}
}

fn solution(puzzle: &str, furthest: bool) -> usize {
    let mut total_steps: usize = 0;
    let mut location = Waypoint::R;

    let mut waypoints: Vec<Waypoint> = puzzle.trim()
        .chars().map(Waypoint::try_from).map(Result::unwrap).collect();

    if furthest {
        waypoints.sort_unstable_by_key(|&w| (6 - w as i32) % 6);
    }

    for next in waypoints {
        let steps = (next - location + 6) % 6;
        let steps = if steps == 0 {6} else {steps};
        total_steps += steps as usize;
        location = next;

    }
    total_steps
}

fn main() -> Result<()> {
    let input: String = utils::get_puzzle_input(2)?;
    println!("The part 1 solution is: {}", solution(&input, false));
    println!("The part 2 solution is: {}", solution(&input, true));
    Ok(())
}