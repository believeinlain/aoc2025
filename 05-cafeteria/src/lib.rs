use std::{collections::BTreeSet, ops::RangeInclusive, str::FromStr};

use range_set::RangeSet;

pub struct Cafeteria {
    fresh_ranges: Vec<RangeInclusive<u64>>,
    ingredients: BTreeSet<u64>,
}
impl Cafeteria {
    pub fn count_fresh_ingredients(&self) -> usize {
        let mut count = 0;

        for id in &self.ingredients {
            if self.is_fresh(*id) {
                count += 1;
            }
        }

        count
    }
    pub fn count_fresh_range(&self) -> u64 {
        let mut count = 0;

        let mut combined_ranges = RangeSet::<[RangeInclusive<u64>; 1]>::new();

        for range in &self.fresh_ranges {
            combined_ranges.insert_range(range.clone());
        }

        for range in combined_ranges.as_ref().iter() {
            count += range.end() + 1 - range.start();
        }

        count
    }
    /// Ingredient is fresh iff it is contained by any freshness ranges
    fn is_fresh(&self, ingredient: u64) -> bool {
        self.fresh_ranges
            .iter()
            .any(|range| range.contains(&ingredient))
    }
}
impl FromStr for Cafeteria {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut fresh_ranges = Vec::new();
        let mut ingredients = BTreeSet::new();

        for line in s.trim().lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.contains('-') {
                // add range
                if let Some((a_str, b_str)) = trimmed.split_once('-') {
                    let a = a_str.parse()?;
                    let b = b_str.parse()?;
                    fresh_ranges.push(a..=b);
                }

                continue;
            }
            // add ingredient

            let id = trimmed.parse()?;
            ingredients.insert(id);
        }

        Ok(Self {
            fresh_ranges,
            ingredients,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::Cafeteria;

    #[test]
    fn validate() {
        const INPUT: &str = "3-5
            10-14
            16-20
            12-18

            1
            5
            8
            11
            17
            32";

        let cafe = Cafeteria::from_str(INPUT).unwrap();

        assert!(!cafe.is_fresh(1));
        assert!(cafe.is_fresh(5));
        assert!(!cafe.is_fresh(8));
        assert!(cafe.is_fresh(11));
        assert!(cafe.is_fresh(17));
        assert!(!cafe.is_fresh(32));

        assert_eq!(cafe.count_fresh_ingredients(), 3);

        assert_eq!(cafe.count_fresh_range(), 14);
    }
}
