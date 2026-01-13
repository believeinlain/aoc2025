use std::ops::RangeInclusive;

use anyhow::anyhow;

type ProductID = usize;

pub struct ProductIDList {
    ranges: Vec<RangeInclusive<ProductID>>,
}
impl ProductIDList {
    pub fn from_input(line: &str) -> Result<Self, anyhow::Error> {
        let mut ranges = Vec::new();

        for range_str in line.trim().split(',') {
            let Some((a_str, b_str)) = range_str.split_once('-') else {
                return Err(anyhow!("Invalid range: {range_str}"));
            };

            let a = a_str.parse()?;
            let b = b_str.parse()?;

            ranges.push(a..=b);
        }

        Ok(Self { ranges })
    }
    pub fn sum_invalid_ids(&self) -> ProductID {
        let mut sum = ProductID::default();

        for range in &self.ranges {
            sum += find_invalid_ids(range.clone())
                .into_iter()
                .sum::<ProductID>();
        }

        sum
    }
}

fn find_invalid_ids(range: RangeInclusive<ProductID>) -> Vec<ProductID> {
    let mut invalid = Vec::new();

    for id in range {
        if !is_valid_id(id) {
            invalid.push(id);
        }
    }

    invalid
}

fn is_valid_id(id: ProductID) -> bool {
    let digits = id.to_string();
    let n = digits.len();

    // iterate through potential factors of n
    for d in 2..=n {
        // must divide evenly to be repeating pattern
        if n % d != 0 {
            continue;
        }
        let pat_len = n / d;

        let (pat, _) = digits.split_at(pat_len);

        if digits.matches(pat).count() == d {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use crate::{ProductIDList, find_invalid_ids};

    #[test]
    fn range_validation() {
        assert_eq!(find_invalid_ids(11..=22), vec![11, 22]);
        assert_eq!(find_invalid_ids(95..=115), vec![99, 111]);
        assert_eq!(find_invalid_ids(998..=1012), vec![999, 1010]);
        assert_eq!(find_invalid_ids(1188511880..=1188511890), vec![1188511885]);
        assert_eq!(find_invalid_ids(222220..=222224), vec![222222]);
        assert_eq!(find_invalid_ids(1698522..=1698528), vec![]);
        assert_eq!(find_invalid_ids(446443..=446449), vec![446446]);
        assert_eq!(find_invalid_ids(38593856..=38593862), vec![38593859]);
        assert_eq!(find_invalid_ids(565653..=565659), vec![565656]);
        assert_eq!(find_invalid_ids(824824821..=824824827), vec![824824824]);
        assert_eq!(find_invalid_ids(2121212118..=2121212124), vec![2121212121]);
    }

    #[test]
    fn list_validation() {
        const LINE: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

        let list = ProductIDList::from_input(LINE).unwrap();

        assert_eq!(list.sum_invalid_ids(), 4174379265);
    }
}
