use std::collections::HashMap;

use aoc2026::aoc_solution;
use itertools::Itertools;

fn main() -> eyre::Result<()> {
    aoc_solution(2, |input| {
        part_1(input)?;
        part_2(input)?;
        Ok(())
    })
}

const POINTS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

fn part_1(input: &str) -> eyre::Result<()> {
    let mut pos = 'r';
    let mut d = 0;

    for c in input.trim().chars() {
        d += distance(pos, c);
        pos = c;
    }

    println!("{d}");

    Ok(())
}

fn part_2(input: &str) -> eyre::Result<()> {
    let mut counts = input
        .trim()
        .chars()
        .map(|c| (c, 1))
        .into_grouping_map()
        .sum();

    let mut pos = 'r';
    let mut total_d = 0;

    let distances = POINTS
        .iter()
        .map(|p1| {
            let distances = POINTS
                .iter()
                .map(|p2| (*p2, distance(*p1, *p2)))
                .sorted_by_key(|(_, d)| *d)
                .rev()
                .collect_vec();

            (*p1, distances)
        })
        .collect::<HashMap<_, _>>();

    loop {
        let next = distances
            .get(&pos)
            .unwrap()
            .iter()
            .find(|(p, _)| counts.get(p).copied().unwrap_or_default() != 0);

        match next {
            None => break,
            Some(&(c, d)) => {
                total_d += d;
                pos = c;

                *counts.get_mut(&c).unwrap() -= 1;
            }
        }
    }

    println!("{total_d}");

    Ok(())
}

fn distance(from: char, to: char) -> usize {
    let (p, _) = POINTS.iter().find_position(|p| **p == from).unwrap();
    let (n, _) = POINTS.iter().find_position(|p| **p == to).unwrap();
    if n > p { n - p } else { POINTS.len() - p + n }
}
