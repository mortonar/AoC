use std::{
    collections::HashMap,
    io::{BufRead, stdin},
};

use anyhow::Result;

fn main() -> Result<()> {
    let ids = parse_input()?;

    let ids = sort_by_count(&ids);
    println!("Part 1: {}", part1(&ids));
    println!("Part 2: {}", part2(&ids));

    Ok(())
}

fn parse_input() -> Result<Vec<usize>> {
    stdin().lock().lines().map(|l| Ok(l?.parse()?)).collect()
}

fn sort_by_count(ids: &[usize]) -> Vec<usize> {
    let mut counts: Vec<_> = ids
        .iter()
        .fold(HashMap::new(), |mut counts, &id| {
            counts.entry(id).and_modify(|c| *c += 1).or_insert(1);
            counts
        })
        .into_iter()
        .collect();

    counts.sort_by_key(|(_id, count)| *count);

    counts.iter().map(|(id, _count)| *id).collect()
}

fn part1(ids: &[usize]) -> usize {
    ids.iter().rev().take(3).product()
}

fn part2(ids: &[usize]) -> usize {
    ids.iter().take(3).product()
}
