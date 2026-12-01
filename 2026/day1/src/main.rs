use std::{
    collections::HashMap,
    io::{BufRead, stdin},
};

use anyhow::Result;

fn main() -> Result<()> {
    let ids = parse_input()?;

    let counts = counts(&ids);
    println!("Part 1: {}", part1(&counts));
    println!("Part 2: {}", part2(&counts));

    Ok(())
}

fn parse_input() -> Result<Vec<usize>> {
    stdin().lock().lines().map(|l| Ok(l?.parse()?)).collect()
}

fn counts(ids: &[usize]) -> Vec<(usize, usize)> {
    let mut counts: Vec<_> = ids
        .iter()
        .fold(HashMap::new(), |mut counts, &id| {
            counts.entry(id).and_modify(|c| *c += 1).or_insert(1);
            counts
        })
        .into_iter()
        .collect();
    counts.sort_by_key(|(_id, count)| *count);
    counts
}

fn part1(counts: &[(usize, usize)]) -> usize {
    counts
        .iter()
        .rev()
        .take(3)
        .map(|(id, _count)| *id)
        .product()
}

fn part2(counts: &[(usize, usize)]) -> usize {
    counts.iter().take(3).map(|(id, _count)| *id).product()
}
