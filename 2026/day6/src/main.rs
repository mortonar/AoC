use std::{
    collections::{HashMap, VecDeque},
    io::{BufRead, stdin},
};

use anyhow::{Result, bail};

fn main() -> Result<()> {
    let lights = parse_input()?;

    println!("Part 1: {}", part1(&lights));
    let (x, y) = part2(&lights, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);
    println!("Part 2: {x},{y}",);

    Ok(())
}

fn parse_input() -> Result<HashMap<usize, Vec<usize>>> {
    let mut lights = HashMap::new();
    for line in stdin().lock().lines() {
        let line = line?;

        let Some((from, tos)) = line.split_once("-") else {
            bail!("ill-formatted line: {line}")
        };
        let from = from.parse()?;
        for to in tos.split(",") {
            let to = to.parse()?;
            [(from, to), (to, from)].iter().for_each(|(f, t)| {
                lights
                    .entry(*f)
                    .and_modify(|tos: &mut Vec<usize>| tos.push(*t))
                    .or_insert(vec![*t]);
            });
        }
    }
    Ok(lights)
}

fn part1(lights: &HashMap<usize, Vec<usize>>) -> usize {
    find_center_bfs(lights)
}

fn find_center_bfs(lights: &HashMap<usize, Vec<usize>>) -> usize {
    let corner_distances: Vec<_> = lights
        .iter()
        .filter_map(|(from, tos)| if tos.len() == 2 { Some(*from) } else { None })
        .map(|corner_id| bfs(lights, corner_id))
        .collect();
    *lights
        .keys()
        .find(|&id| {
            corner_distances
                .iter()
                .all(|cd| cd[id] == corner_distances[0][id])
        })
        .unwrap()
}

fn bfs(lights: &HashMap<usize, Vec<usize>>, id: usize) -> HashMap<usize, usize> {
    let mut queue = VecDeque::from([(id, 0)]);
    let mut visited = HashMap::from([(id, 0)]);
    while let Some((id, dist)) = queue.pop_front() {
        for &to in lights[&id].iter() {
            if let std::collections::hash_map::Entry::Vacant(e) = visited.entry(to) {
                e.insert(dist + 1);
                queue.push_back((to, dist + 1));
            }
        }
    }
    visited
}

const TRANSFORMS: [[i64; 4]; 8] = [
    [1, 0, 0, 1],   // identity
    [0, -1, 1, 0],  // rotate 90
    [-1, 0, 0, -1], // rotate 180
    [0, 1, -1, 0],  // rotate 270
    [-1, 0, 0, 1],  // mirror: negate x
    [1, 0, 0, -1],  // mirror: negate y
    [0, 1, 1, 0],   // mirror: swap x and y
    [0, -1, -1, 0], // mirror: swap and negate both
];

/// [a, b, c, d] is the matrix | a b |, so (x, y) -> (a·x + b·y, c·x + d·y).
///                            | c d |
fn apply(m: [i64; 4], (x, y): (i64, i64)) -> (i64, i64) {
    (m[0] * x + m[1] * y, m[2] * x + m[3] * y)
}

/// Finds the rotation/flip and offset that put each anchor light at its target, then returns
/// where that puts the `query` light.
fn part2(
    lights: &HashMap<usize, Vec<usize>>,
    anchors: [(usize, (i64, i64)); 3],
    query: usize,
) -> (i64, i64) {
    let local = local_coordinates(lights);
    let place = |m: [i64; 4], offset: (i64, i64), id: usize| {
        let (x, y) = apply(m, local[&id]);
        (x + offset.0, y + offset.1)
    };

    let (first_id, (tx, ty)) = anchors[0];
    for m in TRANSFORMS {
        let (x, y) = apply(m, local[&first_id]);
        let offset = (tx - x, ty - y);
        if anchors
            .iter()
            .all(|&(id, target)| place(m, offset, id) == target)
        {
            return place(m, offset, query);
        }
    }
    panic!("no rotation/flip puts the anchor lights at their targets")
}

/// Places every light on the grid with an arbitrary corner A at (0, 0) and a corner B that
/// shares an edge with A at (width, 0). The orientation is arbitrary; part 2 corrects it after.
///
/// In a complete grid, path distance is Manhattan distance, so for a light at (x, y):
///   dist from A = x + y
///   dist from B = (width - x) + y
fn local_coordinates(lights: &HashMap<usize, Vec<usize>>) -> HashMap<usize, (i64, i64)> {
    let corners: Vec<usize> = lights
        .iter()
        .filter_map(|(&id, tos)| (tos.len() == 2).then_some(id))
        .collect();
    let a = corners[0];
    let from_a = bfs(lights, a);
    // The corner opposite A is the farthest away, so the nearest one shares an edge with A.
    let b = *corners[1..].iter().min_by_key(|&&c| from_a[&c]).unwrap();
    let from_b = bfs(lights, b);
    let width = from_a[&b] as i64;

    lights
        .keys()
        .map(|&id| {
            // Math!
            // da = x + y (Manhattan dist since a is (0,0))
            // db = (W − x) + y (b is at (W, 0))
            // da − db = 2x − W, so x = (da − db + W) / 2, and then y = da − x
            let (da, db) = (from_a[&id] as i64, from_b[&id] as i64);
            let x = (da - db + width) / 2;
            (id, (x, da - x))
        })
        .collect()
}
