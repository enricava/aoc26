use std::collections::HashMap;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let instructions: HashMap<u8, i8> = HashMap::from([
        (b'r', 0),
        (b'o', 1),
        (b'y', 2),
        (b'g', 3),
        (b'b', 4),
        (b'v', 5),
    ]);

    let mut acc = 0;
    let mut cur = 0;
    for b in input.lines().next().expect("has line").as_bytes() {
        let mut jump = (instructions[b] - cur).rem_euclid(6);
        if jump == 0 {
            jump = 6;
        }

        cur = instructions[b];
        acc = acc + jump as u64;
    }

    Some(acc)
}

/// Naive: Sort and pass to part1
///
/// Fast: Count how often we jump the max distance for each kind of letter
/// (number of same letters - 1), then calculate the jumped distance when switching
/// letters.
pub fn part_two(input: &str) -> Option<u64> {
    let mut counts: HashMap<u8, u16> = HashMap::new();

    for &b in input.lines().next().expect("has line").as_bytes() {
        *counts.entry(b).or_insert(0) += 1;
    }

    const KEYS: [u8; 6] = [b'r', b'v', b'b', b'g', b'y', b'o'];

    let dist: u64 = counts.values().fold(0, |acc, &count| {
        acc + (count as u64 - 1) * KEYS.len() as u64
    });

    let mut acc_jumps = 0;
    let mut jump: u64 = KEYS.len() as u64 - 1;
    for k in KEYS {
        if !counts.contains_key(&k) {
            jump = jump - 1;
        } else {
            acc_jumps += jump;
            jump = KEYS.len() as u64 - 1;
        }
    }

    Some(dist + acc_jumps + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(37));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(55));
    }
}
