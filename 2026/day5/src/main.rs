use std::{
    collections::HashSet,
    io::{BufRead, stdin},
    str::FromStr,
};

use anyhow::{Error, Result, bail};

fn main() -> Result<()> {
    let buttons = parse_input()?;

    println!("Part 1: {}", part1(&buttons));
    println!("Part 2: {}", part2(&buttons));

    Ok(())
}

fn parse_input() -> Result<Vec<Button>> {
    let mut line = String::new();
    stdin().lock().read_line(&mut line)?;

    line.trim()
        .split_ascii_whitespace()
        .map(|b| b.parse())
        .collect()
}

fn part1(buttons: &[Button]) -> usize {
    reachable_sum_dfs(buttons, &|neighbor: &SearchContext, _visited| {
        neighbor.depth > 3
    })
}

fn part2(buttons: &[Button]) -> usize {
    reachable_sum_dfs(buttons, &|neighbor: &SearchContext, visited| {
        visited.contains(&neighbor.value) || neighbor.value > 9_999
    })
}

#[derive(Debug)]
struct SearchContext {
    depth: usize,
    value: usize,
}

fn reachable_sum_dfs<F>(buttons: &[Button], prune: &F) -> usize
where
    F: Fn(&SearchContext, &HashSet<usize>) -> bool,
{
    let mut stack = vec![SearchContext { depth: 0, value: 0 }];
    let mut visited = HashSet::from([0]);

    while let Some(SearchContext { depth, value }) = stack.pop() {
        visited.insert(value);

        for button in buttons.iter() {
            let neighbor = SearchContext {
                depth: depth + 1,
                value: button.apply(value),
            };
            if !prune(&neighbor, &visited) {
                stack.push(neighbor);
            }
        }
    }

    visited.iter().sum()
}

#[derive(Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, num: usize) -> usize {
        match self {
            Button::Append(n) => num * 10 + *n,
            Button::Multiply(n) => num * *n,
            Button::Divide(n) => num / *n,
            Button::Replace(from, to) => {
                let s = num.to_string();
                s.replace(from, to).parse().unwrap()
            }
            Button::Octal => format!("{num:o}").parse().unwrap(),
            Button::Backspace => num / 10,
        }
    }
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let s = &s[1..s.len() - 1];

        match s {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),
            n if n.starts_with("*") => Ok(Self::Multiply(s[1..].parse()?)),
            n if n.starts_with("/") => Ok(Self::Divide(s[1..].parse()?)),
            n if n.contains("->") => {
                let (from, to) = n.split_once("->").unwrap();
                Ok(Self::Replace(from.to_string(), to.to_string()))
            }
            n if n.chars().all(|c| c.is_ascii_digit()) => Ok(Self::Append(n.parse()?)),
            s => bail!("unrecognized button type: {s}"),
        }
    }
}
