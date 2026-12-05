use std::collections::HashSet;

advent_of_code::solution!(4);

const WILDCARD: u8 = b'?';

fn min_sequence(barcode: &[u8]) -> u64 {
    let mut distinct_letters: HashSet<u8> = HashSet::new();
    for letter in barcode.iter().filter(|&b| *b != WILDCARD) {
        distinct_letters.insert(*letter);
    }

    let min_len = distinct_letters.len();
    if min_len == 0 {
        // All wildcards.
        return 1;
    }

    let max_len = barcode.len();

    for len in min_len..max_len {
        let mut ok = true;

        for (i, &orig) in barcode.iter().enumerate().filter(|&(_, &b)| b != WILDCARD) {
            let mut j = 1;

            while ok && i + j * len < max_len {
                let repetition = barcode[i + j * len];
                ok = orig == repetition || repetition == WILDCARD;
                j += 1;
            }

            if !ok {
                break;
            }
        }

        if ok {
            return len as u64;
        }
    }

    max_len as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let res = input
        .lines()
        .map(|line| line.as_bytes())
        .fold(0, |acc, line| acc + min_sequence(line));

    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    let concat = input.lines().fold(String::new(), |acc, next| acc + next);

    part_one(concat.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
