use std::io::{BufRead, stdin};

use anyhow::Result;

fn main() -> Result<()> {
    let barcodes = parse_input()?;

    println!("Part 1: {}", part1(&barcodes));
    println!("Part 2: {}", part2(&barcodes));

    Ok(())
}

fn parse_input() -> Result<Vec<Vec<char>>> {
    stdin()
        .lock()
        .lines()
        .map(|l| Ok(l?.chars().collect()))
        .collect()
}

fn part1(barcodes: &[Vec<char>]) -> usize {
    barcodes.iter().map(|b| min_instructions(b)).sum()
}

fn part2(barcodes: &[Vec<char>]) -> usize {
    let barcode: Vec<_> = barcodes.iter().flat_map(|b| b.iter().cloned()).collect();
    min_instructions(&barcode)
}

fn min_instructions(barcode: &[char]) -> usize {
    (1..=barcode.len())
        .find(|&length| {
            let mut ins = barcode[0..length].to_vec();
            barcode
                .chunks(length)
                .skip(1)
                .all(|chunk| valid(&mut ins, chunk))
        })
        .unwrap()
}

fn valid(ins: &mut [char], chunk: &[char]) -> bool {
    for i in 0..(ins.len().min(chunk.len())) {
        if ins[i] == '?' && chunk[i] != '?' {
            ins[i] = chunk[i];
        } else if ins[i] != chunk[i] && chunk[i] != '?' {
            return false;
        }
    }
    true
}
