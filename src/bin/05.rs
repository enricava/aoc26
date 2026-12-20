use std::{collections::HashSet, str::FromStr};

advent_of_code::solution!(5);

enum Action {
    Append(u64),
    Mul(u64),
    Div(u64),
    Swap(u64, u64),
    Oct,
    Bksp,
}

#[derive(Debug)]
struct ActionParseErr;

impl FromStr for Action {
    type Err = ActionParseErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let num = |s: &str| s.parse::<u64>().map_err(|_| ActionParseErr);

        let body = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or(ActionParseErr)?;

        if let Some(n) = body.strip_prefix('*') {
            Ok(Self::Mul(num(n)?))
        } else if let Some(n) = body.strip_prefix('/') {
            Ok(Self::Div(num(n)?))
        } else if let Some((a, b)) = body.split_once("->") {
            Ok(Self::Swap(num(a)?, num(b)?))
        } else {
            match body {
                "oct" => Ok(Self::Oct),
                "bksp" => Ok(Self::Bksp),
                n => Ok(Self::Append(num(n)?)),
            }
        }
    }
}

impl Action {
    fn apply_to(&self, acc: u64) -> u64 {
        match self {
            Action::Append(n) => {
                let digits = n.checked_ilog10().unwrap_or(0) + 1;
                acc * 10u64.pow(digits) + n
            }
            Action::Mul(n) => acc * n,
            Action::Div(n) => acc / n,
            Action::Swap(a, b) => acc
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("swapped digits should fit in a u64"),
            Action::Oct => format!("{acc:o}")
                .parse()
                .expect("octal digits should fit in a u64"),
            Action::Bksp => acc / 10,
        }
    }

    /// Like `apply_to`, but does nothing if the result exceeds four digits.
    fn apply_capped_to(&self, acc: u64) -> u64 {
        let result = self.apply_to(acc);
        if result > 9999 { acc } else { result }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let actions: Vec<Action> = input
        .split_whitespace()
        .map(|button| button.parse().expect("parse error"))
        .collect();

    let mut reachable = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..3 {
        let mut next = Vec::new();
        for &value in &frontier {
            for action in &actions {
                let result = action.apply_to(value);
                if reachable.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }

    Some(reachable.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let actions: Vec<Action> = input
        .split_whitespace()
        .map(|button| button.parse().expect("parse error"))
        .collect();

    let mut reachable = HashSet::from([0]);
    let mut frontier = vec![0];

    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &value in &frontier {
            for action in &actions {
                let result = action.apply_capped_to(value);
                if reachable.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }

    Some(reachable.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_actions() {
        let press = |button: &str, value| button.parse::<Action>().unwrap().apply_to(value);

        assert_eq!(press("[3]", 0), 3);
        assert_eq!(press("[3]", 3), 33);
        assert_eq!(press("[12]", 5), 512);
        assert_eq!(press("[*11]", 0), 0);
        assert_eq!(press("[*11]", 123), 1353);
        assert_eq!(press("[/7]", 118), 16);
        assert_eq!(press("[/7]", 16), 2);
        assert_eq!(press("[1->8]", 101), 808);
        assert_eq!(press("[0->8]", 0), 8);
        assert_eq!(press("[oct]", 123), 173);
        assert_eq!(press("[oct]", 173), 255);
        assert_eq!(press("[bksp]", 26), 2);
        assert_eq!(press("[bksp]", 2), 0);
        assert_eq!(press("[bksp]", 0), 0);
    }

    #[test]
    fn test_capped_actions() {
        let press = |button: &str, value| button.parse::<Action>().unwrap().apply_capped_to(value);

        assert_eq!(press("[*2]", 4096), 8192);
        assert_eq!(press("[*2]", 8192), 8192);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
