use std::collections::HashSet;

use anyhow::Result;
use advent_of_code_2026::utils;

#[derive(Eq, PartialEq, Hash)]
struct Coord {
    x: usize,
    y: usize
}

fn solution(puzzle: &str, part_2: bool) -> Result<usize> {
    let mut squares: usize = 0;
    let mut trees: HashSet<Coord> = HashSet::new();
    let rows: Vec<&str> = puzzle.split_whitespace().collect();
    let mut n: usize = rows.len();

    for (y, row) in rows.into_iter().enumerate() {
        n = usize::min(n, row.len());
        for (x, c) in row.chars().enumerate() {
            match c {
                '#' => {trees.insert(Coord{x, y});},
                '.' => {},
                unexpected => {panic!("unexpected character {}", unexpected);}
            }
        }
    }
    for tree in trees.iter() {
        for width in 1..n {
            // tree is assumed to be the top left

            // check top right
            let x = tree.x + width;
            let y = tree.y;
            if !trees.contains(&Coord{x, y}) {
                continue;
            }
            // check bottom right
            let y = y + width;
            if !trees.contains(&Coord{x, y}) {
                continue;
            }
            // check bottom left
            let x = x - width;
            if !trees.contains(&Coord{x, y}) {
                continue;
            }
            // square discovered
            squares += 1;
        }
    }

    Ok(squares)
}

fn main() -> Result<()> {
    let input: String = utils::get_puzzle_input(3)?;
    println!("The part 1 solution is: {}", solution(&input, false)?);
    // println!("The part 2 solution is: {}", solution(&input, true));
    Ok(())
}