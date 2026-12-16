use std::{
    collections::HashMap,
    io::{BufRead, stdin},
    str::FromStr,
};

use anyhow::{Error, Result, bail};
use z3::{SatResult, Solver, ast::Real};

fn main() -> Result<()> {
    let instructions = parse_input()?;

    let (x, y) = part1(&instructions);
    println!("Part 1: {x},{y}");
    let (x, y) = part2(&instructions)?;
    println!("Part 2: {x},{y}");

    Ok(())
}

fn parse_input() -> Result<Vec<Instruction>> {
    stdin().lock().lines().map(|l| l?.parse()).collect()
}

#[derive(Debug)]
struct Instruction {
    location: String,
    ins_type: InsType,
}

#[derive(Debug)]
enum InsType {
    At(isize, isize),
    From(isize, isize, String),
    Between(String, String),
}

fn part1(instructions: &[Instruction]) -> (isize, isize) {
    search(instructions, &"SHOVEL".to_string())
}

/// Hands every instruction to z3 as a constraint, with x and y solved independently.
fn part2(instructions: &[Instruction]) -> Result<(isize, isize)> {
    Ok((
        solve_axis(instructions, "x", 0)?,
        solve_axis(instructions, "y", 1)?,
    ))
}

fn solve_axis(instructions: &[Instruction], axis: &str, idx: usize) -> Result<isize> {
    // Coordinates are reals: "exactly halfway" can land intermediate locations on half-integers.
    let var = |name: &str| Real::new_const(format!("{name}_{axis}"));
    let num = |x: isize, y: isize| Real::from_rational([x, y][idx] as i64, 1);
    let solver = Solver::new();
    for ins in instructions {
        let loc = var(&ins.location);
        match &ins.ins_type {
            InsType::At(x, y) => solver.assert(loc.eq(num(*x, *y))),
            InsType::From(dx, dy, other) => solver.assert(loc.eq(var(other) + num(*dx, *dy))),
            InsType::Between(l1, l2) => solver.assert((&loc + &loc).eq(var(l1) + var(l2))),
        }
    }

    let target = var("X");
    if solver.check() != SatResult::Sat {
        bail!("{axis}: constraints are unsatisfiable");
    }
    let Some(value) = solver.get_model().and_then(|m| m.eval(&target, true)) else {
        bail!("{axis}: no value for X in model");
    };

    // Make sure the answer is forced, not just one of several possibilities.
    solver.assert(target.ne(&value));
    if solver.check() != SatResult::Unsat {
        bail!("{axis}: X is not uniquely determined (one possibility: {value})");
    }
    match value.as_rational() {
        Some((n, 1)) => Ok(n as isize),
        _ => bail!("{axis}: X is not an integer: {value}"),
    }
}

fn search(instructions: &[Instruction], loc: &String) -> (isize, isize) {
    let mut resolved: HashMap<String, (isize, isize)> = HashMap::new();
    while !resolved.contains_key(loc) {
        for ins in instructions.iter() {
            ins.resolve(&mut resolved);
        }
    }
    resolved[loc]
}

impl Instruction {
    fn resolve(&self, resolved: &mut HashMap<String, (isize, isize)>) {
        match &self.ins_type {
            InsType::At(x, y) => {
                resolved.insert(self.location.clone(), (*x, *y));
            }
            InsType::From(xd, yd, other) => {
                if let Some(&(ox, oy)) = resolved.get(other) {
                    resolved.insert(self.location.clone(), (ox + *xd, oy + *yd));
                } else if let Some(&(sx, sy)) = resolved.get(&self.location) {
                    resolved.insert(other.to_string(), (sx - *xd, sy - *yd));
                }
            }
            InsType::Between(l1, l2) => {
                let mid = resolved.get(&self.location).copied();
                let p1 = resolved.get(l1).copied();
                let p2 = resolved.get(l2).copied();
                match (mid, p1, p2) {
                    // Both endpoints known: the midpoint follows.
                    (None, Some((x1, y1)), Some((x2, y2))) => {
                        resolved.insert(self.location.clone(), (x1.midpoint(x2), y1.midpoint(y2)));
                    }
                    // Midpoint and one endpoint known: reflect the endpoint through the midpoint.
                    // NB: assumes the original endpoints summed to an even number (no rounding).
                    (Some((mx, my)), Some((x1, y1)), None) => {
                        resolved.insert(l2.clone(), (2 * mx - x1, 2 * my - y1));
                    }
                    (Some((mx, my)), None, Some((x2, y2))) => {
                        resolved.insert(l1.clone(), (2 * mx - x2, 2 * my - y2));
                    }
                    _ => {}
                }
            }
        }
    }
}

impl FromStr for Instruction {
    type Err = Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let tokens: Vec<_> = s.split_ascii_whitespace().collect();
        match tokens.as_slice() {
            [loc, "is", "at", x_y] => {
                let Some((x, y)) = x_y.split_once(',') else {
                    bail!("ill formatted 'at' instruction: {s}");
                };
                Ok(Instruction {
                    location: loc.to_string(),
                    ins_type: InsType::At(x.parse()?, y.parse()?),
                })
            }
            [loc, "is", diff, "from", other] => {
                let Some((xd, yd)) = diff.split_once(',') else {
                    bail!("ill formatted 'from' instruction: {s}");
                };
                Ok(Instruction {
                    location: loc.to_string(),
                    ins_type: InsType::From(xd.parse()?, yd.parse()?, other.parse()?),
                })
            }
            [loc, "is", "between", l1, "and", l2] => Ok(Instruction {
                location: loc.to_string(),
                ins_type: InsType::Between(l1.to_string(), l2.to_string()),
            }),
            _ => bail!("unknown instruction type: {s}"),
        }
    }
}
