use std::io::stdin;

use anyhow::{Result, bail};

fn main() -> Result<()> {
    let init_seq = parse_input()?;

    println!("Part 1: {}", part1(&init_seq));
    println!("Part 2: {}", part2(&init_seq)?);

    Ok(())
}

fn parse_input() -> Result<Vec<String>> {
    let mut line = String::new();
    stdin().read_line(&mut line)?;

    Ok(line.trim().split(',').map(str::to_string).collect())
}

fn part1(init_seq: &[String]) -> usize {
    init_seq.iter().map(|s| hash(s)).sum()
}

fn part2(init_seq: &[String]) -> Result<usize> {
    let mut map = HashMap::new();
    for step in init_seq.iter() {
        if let Some((label, focal)) = step.split_once('=') {
            map.insert(label, focal.parse()?);
        } else if let Some((label, rem)) = step.split_once('-') {
            if !rem.is_empty() {
                bail!("ill-formatted step: {step}");
            }

            map.remove(label);
        } else {
            bail!("ill-formatted step: {step}");
        }
    }

    Ok((1..)
        .zip(map.boxes.iter())
        .flat_map(|(bn, bx)| (1..).zip(bx.iter()).map(move |(ln, l)| bn * ln * l.focal))
        .sum())
}

fn hash(s: &str) -> usize {
    s.chars().fold(0, |val, c| ((val + c as usize) * 17) % 256)
}

#[derive(Debug)]
struct HashMap {
    boxes: Vec<Vec<Lens>>,
}

#[derive(Debug, Clone)]
struct Lens {
    label: String,
    focal: usize,
}

impl HashMap {
    fn new() -> Self {
        Self {
            boxes: vec![vec![]; 256],
        }
    }

    fn insert(&mut self, label: &str, focal: usize) {
        let hsh = hash(label);
        let bx = &mut self.boxes[hsh];
        if let Some(idx) = bx.iter().position(|p| p.label == label) {
            bx[idx].focal = focal;
        } else {
            bx.push(Lens {
                label: label.to_string(),
                focal,
            });
        }
    }

    fn remove(&mut self, label: &str) {
        let hsh = hash(label);
        let bx = &mut self.boxes[hsh];
        if let Some(idx) = bx.iter().position(|p| p.label == label) {
            bx.remove(idx);
        }
    }
}
