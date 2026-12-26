use aoc2026::aoc_solution;
use itertools::Itertools;

fn main() -> eyre::Result<()> {
    aoc_solution(1, |input| {
        part_1(input)?;
        part_2(input)?;
        Ok(())
    })
}

fn part_1(input: &str) -> eyre::Result<()> {
    let counts = input
        .lines()
        .map(|line| (line, 1))
        .into_grouping_map()
        .sum();

    let result = counts
        .into_iter()
        .sorted_by(|(_, c1), (_, c2)| c1.cmp(c2).reverse())
        .take(3)
        .flat_map(|(v, _)| v.parse::<i32>())
        .product::<i32>();

    println!("{result:?}");

    Ok(())
}

fn part_2(input: &str) -> eyre::Result<()> {
    let counts = input
        .lines()
        .map(|line| (line, 1))
        .into_grouping_map()
        .sum();

    let result = counts
        .into_iter()
        .sorted_by(|(_, c1), (_, c2)| c1.cmp(c2))
        .take(3)
        .flat_map(|(v, _)| v.parse::<i32>())
        .product::<i32>();

    println!("{result:?}");

    Ok(())
}
