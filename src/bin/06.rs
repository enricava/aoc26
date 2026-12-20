use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let mut adj: HashMap<u16, HashSet<u16>> = HashMap::new();

    for line in input.lines() {
        let (u, vs) = line.split_once('-').expect("missing '-'");
        let u: u16 = u.parse().expect("u");

        for v in vs.split(',') {
            let v: u16 = v.parse().expect("v");
            adj.entry(u).or_default().insert(v);
            adj.entry(v).or_default().insert(u);
        }
    }

    let mut queue: VecDeque<u16> = adj
        .iter()
        .filter(|(_, vs)| vs.len() == 2)
        .map(|(&u, _)| u)
        .collect();

    let mut seen: HashSet<u16> = queue.iter().copied().collect();
    let mut center = None;

    while let Some(u) = queue.pop_front() {
        center = Some(u);
        for &v in &adj[&u] {
            if seen.insert(v) {
                queue.push_back(v);
            }
        }
    }

    center.map(u64::from)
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
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
