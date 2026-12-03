use std::io::stdin;

use anyhow::Result;

fn main() -> Result<()> {
    let program = parse_input()?;

    println!("Part 1: {}", part1(&program));
    println!("Part 2: {}", part2(&program));

    Ok(())
}

fn parse_input() -> Result<String> {
    let mut program = String::new();
    stdin().read_line(&mut program)?;
    Ok(program.trim().to_string())
}

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn part1(program: &str) -> usize {
    let mut chars = program.chars();
    run(|_wp_idx: usize| chars.next())
}

fn part2(program: &str) -> usize {
    let mut program: Vec<_> = program.chars().collect();
    run(|wp_idx: usize| {
        if program.is_empty() {
            return None;
        }

        let mut ins_idx = wp_idx;
        loop {
            if let Some(idx) = program.iter().position(|i| *i == WAYPOINTS[ins_idx]) {
                ins_idx = idx;
                break;
            }
            ins_idx = if ins_idx == 0 { 5 } else { ins_idx - 1 };
        }
        Some(program.remove(ins_idx))
    })
}

fn run<F>(mut next_ins: F) -> usize
where
    F: FnMut(usize) -> Option<char>,
{
    let mut w_idx = 0;
    let mut dist = 0;
    while let Some(ins) = next_ins(w_idx) {
        loop {
            dist += 1;
            w_idx = (w_idx + 1) % 6;

            if WAYPOINTS[w_idx] == ins {
                break;
            }
        }
    }
    dist
}
