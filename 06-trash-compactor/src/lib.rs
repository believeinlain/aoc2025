use std::{ num::ParseIntError, str::FromStr};

use anyhow::anyhow;

pub struct Homework {
    math: Grid<Symbol>,
}
impl Homework {
    pub fn solve_problem(&self, n: usize) -> Result<u64, anyhow::Error> {
        let num_syms = self.math.height;
        let mut result = None;

        for i in 0..num_syms {
            let Some(symbol) = self.math.get(i, n) else {
                return Err(anyhow!("missing expected symbol"));
            };
        }

        result.ok_or(anyhow!("failed to produce result, no operator"))
    }
    pub fn total_sum(&self) -> Result<u64, anyhow::Error> {
        let mut sum = 0;
        for i in 0..self.num_problems() {
            sum += self.solve_problem(i)?;
        }
        Ok(sum)
    }
    fn num_problems(&self) -> usize {
        self.math.width
    }
}
impl FromStr for Homework {
    type Err = ParseIntError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        let num_rows = s.lines().count();
        let num_cols = s.lines().next().unwrap_or_default().trim().len();

        let mut math = Grid::new(num_cols, num_rows);

        for (i, line) in s.lines().enumerate() {
            for (j, c) in line.chars().enumerate() {
                let Some(pos) = math.get_mut(i, j) else {
                    continue;
                };
                *pos = Symbol::new(c);
            }

            for sym in line.split_whitespace() {
                row.push(Symbol::from_str(sym)?);
            }

            math.add_row(row);
        }

        Ok(Self { math })
    }
}

#[derive(Default, Clone, Copy)]
enum Symbol {
    #[default]
    Empty,
    Digit(u32),
    Add,
    Mul,
}
impl Symbol {
    fn new(c: char) -> Option<Self> {
        match c {
            n if n.is_digit(10) => Some(Self::Digit(n.to_digit(10)?)),
            '*' => Some(Self::Mul),
            '+' => Some(Self::Add),
            ' ' => Some(Self::Empty),
            _ => None
        }
    }
}

#[derive(Default)]
struct Grid<T> {
    rows: Vec<Vec<T>>,
    width: usize,
    height: usize,
}
impl<T> Grid<T>
where
    T: Clone + Default,
{
    fn new(width: usize, height: usize) -> Self {
        Self {
            rows: vec![vec![T::default(); width]; height],
            width,
            height,
        }
    }
    fn add_row(&mut self, row: Vec<T>) {
        self.width = row.len();
        self.rows.push(row);
        self.height = self.rows.len();
    }
    fn get(&self, row: usize, col: usize) -> Option<&T> {
        self.rows.get(row).and_then(|row| row.get(col))
    }
    fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        self.rows.get_mut(row).and_then(|row| row.get_mut(col))
    }
    fn for_each_adjacent(&self, row: usize, col: usize, mut f: impl FnMut(&T, usize, usize)) {
        let (r, c) = (row as isize, col as isize);
        for i in (r - 1)..=(r + 1) {
            if i < 0 {
                continue;
            }
            for j in (c - 1)..=(c + 1) {
                if j < 0 {
                    continue;
                }
                if i == r && j == c {
                    continue;
                }
                let (i, j) = (i as usize, j as usize);
                let Some(space) = self.get(i, j) else {
                    continue;
                };
                f(space, i, j)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::Homework;

    #[test]
    fn validate() {
        const INPUT: &str = "
            123 328  51 64 
            45 64  387 23 
            6 98  215 314
            *   +   *   + ";

        let hw = Homework::from_str(INPUT).unwrap();

        assert_eq!(hw.solve_problem(0).unwrap(), 33210);
        assert_eq!(hw.solve_problem(1).unwrap(), 490);
        assert_eq!(hw.solve_problem(2).unwrap(), 4243455);
        assert_eq!(hw.solve_problem(3).unwrap(), 401);

        assert_eq!(hw.total_sum().unwrap(), 4277556);
    }
}
