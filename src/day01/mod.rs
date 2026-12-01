use std::collections::HashMap;

use anyhow::{Context, Result};
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[aoc_generator(day01)]
pub fn input_generator(input: &str) -> Result<Vec<i32>> {
    input
        .lines()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i32>().context("failed to parse int"))
        .collect::<Result<Vec<_>>>()
}

fn histogram(input: &[i32]) -> HashMap<&i32, i32> {
    let mut map = HashMap::new();

    for item in input {
        map.entry(item).and_modify(|c| *c += 1).or_insert(1);
    }

    map
}

#[aoc(day01, part1)]
pub fn solve_part1(input: &[i32]) -> Result<i32> {
    let map = histogram(input);
    let result = map
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .take(3)
        .map(|(k, _)| k)
        .cloned()
        .product();

    Ok(result)
}

#[aoc(day01, part2)]
pub fn solve_part2(input: &[i32]) -> Result<i32> {
    let map = histogram(input);
    let result = map
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .rev()
        .take(3)
        .map(|(k, _)| k)
        .cloned()
        .product();

    Ok(result)
}

#[cfg(test)]
mod test {
    use super::*;

    fn sample_input() -> Result<Vec<i32>> {
        input_generator(
            "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
        )
    }

    #[test]
    fn day1_part1() -> Result<()> {
        let input = sample_input()?;
        let result = solve_part1(&input)?;
        assert_eq!(186276, result);

        Ok(())
    }

    #[test]
    fn day1_part2() -> Result<()> {
        let input = sample_input()?;
        let result = solve_part2(&input)?;
        assert_eq!(193050, result);

        Ok(())
    }
}
