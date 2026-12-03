advent_of_code::solution!(3);

#[derive(Debug, PartialEq, Eq)]
enum CellType {
    Empty,
    Tree,
}

impl From<u8> for CellType {
    fn from(value: u8) -> Self {
        match value {
            b'.' => CellType::Empty,
            b'#' => CellType::Tree,
            _ => unreachable!(),
        }
    }
}

pub struct Cell {
    kind: CellType,
}

impl Cell {
    fn new(t: CellType) -> Self {
        Self { kind: t }
    }
}

impl From<u8> for Cell {
    fn from(value: u8) -> Self {
        Cell::new(CellType::from(value))
    }
}

pub fn read_matrix(input: &str) -> Vec<Vec<Cell>> {
    let mut matrix = Vec::new();

    input.lines().for_each(|line| {
        let mut row = Vec::new();

        line.bytes().for_each(|c| row.push(Cell::from(c)));

        matrix.push(row);
    });

    matrix
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = read_matrix(input);

    let mut acc = 0;

    let n = grid.len();
    let m = grid[0].len();

    for j in 0..m {
        for i in 0..n {
            if grid[i][j].kind == CellType::Tree {
                for k in i + 1..n {
                    if grid[k][j].kind == CellType::Tree {
                        let len = k - i;

                        if j + len < m
                            && grid[i][j + len].kind == CellType::Tree
                            && grid[k][j + len].kind == CellType::Tree
                        {
                            acc += 1;
                        }
                    }
                }
            }
        }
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
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
