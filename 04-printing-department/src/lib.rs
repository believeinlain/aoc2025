use std::{collections::BTreeSet, str::FromStr};

use anyhow::{Ok, anyhow};

const ROLL: char = '@';
const EMPTY: char = '.';

#[derive(Default, Clone, Copy)]
struct Space {
    contains_roll: bool,
}
impl Space {
    fn new(contains_roll: bool) -> Self {
        Self { contains_roll }
    }
}
impl TryFrom<char> for Space {
    type Error = anyhow::Error;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            EMPTY => Ok(Self::new(false)),
            ROLL => Ok(Self::new(true)),
            _ => Err(anyhow!("invalid character: {value}")),
        }
    }
}

pub struct Warehouse {
    grid: Grid<Space>,
}
impl Warehouse {
    pub fn count_and_remove_accessible_rolls(&mut self) -> usize {
        let mut result = 0;
        let mut adjacent_count_grid = Grid::<usize>::new(self.grid.width, self.grid.height);
        let mut rolls_to_remove = BTreeSet::new();

        // initialize adjacency count

        for (r, row) in adjacent_count_grid.rows.iter_mut().enumerate() {
            for (c, num_adjacent) in row.iter_mut().enumerate() {
                *num_adjacent = 0;

                self.grid.for_each_adjacent(r, c, |space, _i, _j| {
                    if space.contains_roll {
                        *num_adjacent += 1;
                    }
                });
            }
        }

        // initialize rolls to remove

        for (r, row) in adjacent_count_grid.rows.iter().enumerate() {
            for (c, num_adjacent) in row.iter().enumerate() {
                let Some(space) = self.grid.get(r, c) else {
                    continue;
                };
                if *num_adjacent < 4 && space.contains_roll {
                    rolls_to_remove.insert((r, c));
                }
            }
        }

        while let Some((row, col)) = rolls_to_remove.pop_first() {
            // remove roll
            if let Some(space) = self.grid.get_mut(row, col) {
                space.contains_roll = false;
            }

            // update adjacency
            self.grid.for_each_adjacent(row, col, |space, i, j| {
                if let Some(count) = adjacent_count_grid.get_mut(i, j).map(|count| {
                    *count -= 1;
                    *count
                }) && space.contains_roll
                    && count < 4
                {
                    rolls_to_remove.insert((i, j));
                }
            });

            // increment result count
            result += 1;
        }

        result
    }
    pub fn count_accessible_rolls(&self) -> usize {
        let mut result = 0;

        for (r, row) in self.grid.rows.iter().enumerate() {
            for (c, center) in row.iter().enumerate() {
                let mut adjacent_rolls = 0;

                if !center.contains_roll {
                    continue;
                }

                self.grid.for_each_adjacent(r, c, |space, _i, _j| {
                    if space.contains_roll {
                        adjacent_rolls += 1;
                    }
                });

                if adjacent_rolls < 4 {
                    result += 1;
                }
            }
        }

        result
    }
}
impl FromStr for Warehouse {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut rows = Vec::new();
        let mut width = 0;

        for line in s.lines() {
            let trimmed = line.trim();

            // ignore empty lines
            if trimmed.is_empty() {
                continue;
            }

            let row = trimmed
                .chars()
                .map(Space::try_from)
                .collect::<Result<Vec<_>, _>>()?;

            width = row.len();
            rows.push(row);
        }
        let height = rows.len();

        Ok(Self {
            grid: Grid {
                rows,
                width,
                height,
            },
        })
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

    use crate::Warehouse;

    #[test]
    fn validate() {
        const INPUT: &str = "
            ..@@.@@@@.
            @@@.@.@.@@
            @@@@@.@.@@
            @.@@@@..@.
            @@.@@@@.@@
            .@@@@@@@.@
            .@.@.@.@@@
            @.@@@.@@@@
            .@@@@@@@@.
            @.@.@@@.@.";

        let wh = Warehouse::from_str(INPUT).unwrap();

        assert_eq!(wh.count_accessible_rolls(), 13);

        let mut wh = wh;

        assert_eq!(wh.count_and_remove_accessible_rolls(), 43);
    }
}
