use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

fn count_order(input: &str) -> Vec<u16> {
    let nums: Vec<u16> = input
        .lines()
        .map(|line| line.parse::<u16>().expect("should be a number"))
        .collect();

    let mut counts: HashMap<u16, u16> = HashMap::new();
    for &n in &nums {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut sorted: Vec<u16> = counts.keys().copied().collect();
    sorted.sort_by_key(|num| Reverse(counts[num]));

    sorted
}

pub fn part_one(input: &str) -> Option<u64> {
    let sorted = count_order(input);
    let mut acc: u64 = 1;
    for i in 0..=2 {
        acc *= sorted[i] as u64
    }

    Some(acc)
}

pub fn part_two(input: &str) -> Option<u64> {
    let sorted = count_order(input);
    let mut acc: u64 = 1;
    let n = sorted.len();
    for i in 0..=2 {
        acc *= sorted[n - i - 1] as u64
    }

    Some(acc)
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
        assert_eq!(result, Some(193050));
    }
}
