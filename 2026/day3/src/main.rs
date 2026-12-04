use std::collections::HashSet;
use std::io::{BufRead, stdin};

use anyhow::{Result, bail};

fn main() -> Result<()> {
    let map = parse_input()?;

    println!("Part 1: {}", part1(&map));
    println!("Part 2: {}", part2(&map));

    Ok(())
}

fn parse_input() -> Result<Map> {
    let mut trees = Vec::new();
    for (row, line) in stdin().lock().lines().enumerate() {
        for (col, c) in line?.chars().enumerate() {
            if c == '#' {
                trees.push((row as isize, col as isize));
            } else if c != '.' {
                bail!("unrecognized character: {c}");
            }
        }
    }
    Ok(Map { trees })
}

fn part1(map: &Map) -> usize {
    map.count_squares(false)
}

fn part2(map: &Map) -> usize {
    map.count_squares(true)
}

#[derive(Debug)]
struct Map {
    trees: Vec<(isize, isize)>,
}

impl Map {
    fn count_squares(&self, include_tilted: bool) -> usize {
        let tree_set: HashSet<_> = self.trees.iter().copied().collect();
        let mut count = 0;
        for (i, &(a_x, a_y)) in self.trees.iter().enumerate() {
            for &(b_x, b_y) in &self.trees[i + 1..] {
                let (dx, dy) = (b_x - a_x, b_y - a_y);
                if !include_tilted && dx != 0 && dy != 0 {
                    continue;
                }
                for (px, py) in [(dy, -dx), (-dy, dx)] {
                    if tree_set.contains(&(a_x + px, a_y + py))
                        && tree_set.contains(&(b_x + px, b_y + py))
                    {
                        count += 1;
                    }
                }
            }
        }
        // Each square is found once from each of its 4 sides
        count / 4
    }
}
