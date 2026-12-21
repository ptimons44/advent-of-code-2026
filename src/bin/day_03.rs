use std::collections::HashSet;

use anyhow::Result;
use advent_of_code_2026::utils;

#[derive(Eq, PartialEq, Hash, Debug)]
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
        for l in 1..n {
            let range = if part_2 {0..n} else {0..1};
            for w in range.clone() {
                // check top right
                let x = tree.x + l;
                let y = tree.y + w;
                if !trees.contains(&Coord{x, y}) {
                    continue;
                }

                // check bottom right
                if w > x {
                    continue;
                }
                let x = x - w;
                let y = y + l;
                if !trees.contains(&Coord{x, y}) {
                    continue;
                }

                // check bottom left
                if l > x || w > y {
                    continue;
                }
                let x = x - l;
                let y = y - w;
                if !trees.contains(&Coord{x, y}) {
                    continue;
                }

                squares += 1;
            }
        }
    }
    
    Ok(squares)
}

fn main() -> Result<()> {
    let input: String = utils::get_puzzle_input(3)?;
    println!("The part 1 solution is: {}", solution(&input, false)?);
    println!("The part 2 solution is: {}", solution(&input, true)?);
    Ok(())
}