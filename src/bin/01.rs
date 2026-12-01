use std::{cmp::Reverse, collections::HashMap, iter::Map};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let nums: Vec<u16> = input
        .lines()
        .map(|line| line.parse::<u16>().expect("should be a number"))
        .collect();

    let mut counts = HashMap::<u16, u16>::new();
    for &n in &nums {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut sorted: Vec<u16> = counts.keys().copied().collect();
    sorted.sort_by_key(|num| Reverse(counts[num]));

    let mut acc: u64 = 1;
    for i in 0..3 {
        acc *= sorted[i] as u64
    }

    Some(acc)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
