use std::collections::BinaryHeap;

use anyhow::Result;
use advent_of_code_2026::utils;

/// the list of ids is ~2000 newline seperated non-negative integers \in [000, 999]
fn solution(puzzle: &str, most_common: bool) -> Result<usize> {
    let mut id_counts: [usize; 1000] = [0; 1000];
    for id in puzzle.trim().split_whitespace().map(str::parse::<usize>) {
        let id = id.unwrap();
        if id > 999 {
            panic!("unexpected ID");
        }
        id_counts[id] += 1;
    }

    let mut heap = BinaryHeap::new();
    for id in 0..1000 {
        let count: &usize = &id_counts[id];
        if *count == 0 {
            continue;
        }
        let count = *count as isize;
        let priority = if most_common {count} else {-count};
        if count != 0 {
            heap.push((priority, id));
        }

    }

    let (_, t1) = heap.pop().unwrap();
    let (_, t2) = heap.pop().unwrap();
    let (_, t3) = heap.pop().unwrap();
    Ok(t1*t2*t3)
}

fn main() -> Result<()> {
    let input: String = utils::get_puzzle_input(1)?;
    println!("The part 1 solution is: {}", solution(&input, true)?);
    println!("The part 2 solution is: {}", solution(&input, false)?);
    Ok(())
}