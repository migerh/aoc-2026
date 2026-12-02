use std::collections::{HashMap, HashSet};

use anyhow::Result;
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

use crate::utils::AocError;

#[aoc_generator(day02)]
pub fn input_generator(input: &str) -> Result<Vec<char>> {
    Ok(input.chars().collect::<Vec<_>>())
}

fn build_matrix(waypoints: &str) -> HashMap<(char, char), i128> {
    let mut map = HashMap::new();

    for (index_start, char_start) in waypoints.chars().enumerate() {
        for (index_end, char_end) in waypoints.chars().enumerate() {
            let end = index_end as i128;
            let start = index_start as i128;
            let distance = end - start;
            let distance = if distance <= 0 {
                distance + 6
            } else {
                distance
            };

            map.entry((char_start, char_end)).or_insert(distance);
        }
    }

    map
}

#[aoc(day02, part1)]
pub fn solve_part1(input: &[char]) -> Result<i128> {
    let map = build_matrix("roygbv");

    let result = [&['r'], input]
        .concat()
        .windows(2)
        .map(|s| map.get(&(s[0], s[1])))
        .collect::<Option<Vec<_>>>()
        .ok_or(AocError::GenericError)?
        .into_iter()
        .sum::<i128>();

    Ok(result)
}

fn distance(start: char, end: char) -> Option<i128> {
    let waypoints = "roygbv";
    let start_index = waypoints.chars().find_position(|c| c == &start)?.0 as i128;
    let end_index = waypoints.chars().find_position(|c| c == &end)?.0 as i128;

    let distance = end_index - start_index;
    let distance = if distance <= 0 {
        distance + 6
    } else {
        distance
    };
    Some(distance)
}

#[aoc(day02, part2)]
pub fn solve_part2(input: &[char]) -> Result<i128> {
    let mut histogram = HashMap::new();

    for c in input {
        histogram.entry(c).and_modify(|n| *n += 1).or_insert(1);
    }

    let mut last = 'r';
    let mut done = HashSet::new();
    let mut result = 0;
    while done.len() != histogram.keys().len() {
        let next = histogram
            .keys()
            .filter(|k| !done.contains(**k))
            .map(|k| Some((**k, distance(last, **k)?)))
            .collect::<Option<Vec<(char, i128)>>>()
            .ok_or(AocError::GenericError)?
            .into_iter()
            .max_by(|a, b| a.1.cmp(&b.1))
            .ok_or(AocError::GenericError)?;

        let dist = distance(last, next.0).ok_or(AocError::GenericError)?;
        let num = histogram.get(&next.0).ok_or(AocError::GenericError)?;
        result += dist;
        result += 6 * (num - 1);
        last = next.0;
        done.insert(last);
    }

    Ok(result)
}

#[cfg(test)]
mod test {
    use super::*;

    fn input1() -> Result<Vec<char>> {
        input_generator("obbvb")
    }

    fn input2() -> Result<Vec<char>> {
        input_generator("roygbv")
    }

    fn input3() -> Result<Vec<char>> {
        input_generator("vbgyor")
    }

    fn input4() -> Result<Vec<char>> {
        input_generator("vvvvvv")
    }

    #[test]
    fn part1_input1() -> Result<()> {
        let input = input1()?;
        assert_eq!(16, solve_part1(&input)?);

        Ok(())
    }

    #[test]
    fn part1_input2() -> Result<()> {
        let input = input2()?;
        assert_eq!(11, solve_part1(&input)?);

        Ok(())
    }

    #[test]
    fn part1_input3() -> Result<()> {
        let input = input3()?;
        assert_eq!(30, solve_part1(&input)?);

        Ok(())
    }

    #[test]
    fn part1_input4() -> Result<()> {
        let input = input4()?;
        assert_eq!(35, solve_part1(&input)?);

        Ok(())
    }

    fn input5() -> Result<Vec<char>> {
        input_generator("vrvbvg")
    }

    fn input6() -> Result<Vec<char>> {
        input_generator("groovyyoyo")
    }

    fn input7() -> Result<Vec<char>> {
        input_generator("roygbvroygbvroygbv")
    }

    #[test]
    fn part2_input5() -> Result<()> {
        let input = input5()?;
        assert_eq!(33, solve_part2(&input)?);

        Ok(())
    }

    #[test]
    fn part2_input6() -> Result<()> {
        let input = input6()?;
        assert_eq!(55, solve_part2(&input)?);

        Ok(())
    }

    #[test]
    fn part2_input7() -> Result<()> {
        let input = input7()?;
        assert_eq!(103, solve_part2(&input)?);

        Ok(())
    }

    #[test]
    fn part2_input_sample() -> Result<()> {
        let input = input_generator("rybryb")?;
        assert_eq!(32, solve_part2(&input)?);
        Ok(())
    }
}
