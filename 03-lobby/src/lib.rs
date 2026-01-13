use std::str::FromStr;

use anyhow::{Ok, anyhow};

pub struct BatteryBanks {
    banks: Vec<Bank>,
}
impl BatteryBanks {
    pub fn safe_output_joltage(&self) -> u64 {
        self.banks.iter().map(|b| b.max_safe_joltage()).sum()
    }
    pub fn max_joltage(&self, n: usize) -> u64 {
        self.banks.iter().map(|b| b.max_joltage(n)).sum()
    }
}
impl FromStr for BatteryBanks {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut banks = Vec::new();

        for line in s.lines() {
            let bank = Bank::from_str(line.trim())?;
            banks.push(bank);
        }

        Ok(Self { banks })
    }
}

struct Bank {
    bats: Vec<u32>,
}
impl Bank {
    /// Max joltage with only two batteries
    fn max_safe_joltage(&self) -> u64 {
        let mut max = 0u64;

        for (i, tens) in self.bats.iter().enumerate() {
            for ones in &self.bats[(i + 1)..] {
                let joltage = (tens * 10 + ones) as u64;

                if joltage > max {
                    max = joltage;
                }
            }
        }

        max
    }
    /// Max joltage with n batteries
    fn max_joltage(&self, n: usize) -> u64 {
        let num_bats = self.bats.len();

        // Place index after the last digit, start of search for the next
        let mut start = 0;

        let mut total = 0u64;

        for digit_index in 0..n {
            let digits_left = n - digit_index - 1;

            let mut chosen_index = start;
            let mut chosen_value = self.bats[chosen_index];
            for index in start..(num_bats - digits_left) {
                let value = self.bats[index];
                if value > chosen_value {
                    chosen_index = index;
                    chosen_value = value;
                }
            }
            let value = (chosen_value as u64) * 10u64.pow(digits_left as u32);
            total += value;

            start = chosen_index + 1;
        }

        total
    }
}
impl FromStr for Bank {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bats: Vec<_> = s
            .chars()
            .map(|c| c.to_digit(10).ok_or(anyhow!("invalid digit: {c}")))
            .collect::<Result<Vec<_>, _>>()?;
        if bats.is_empty() {
            Err(anyhow!("empty battery bank"))
        } else {
            Ok(Self { bats })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::BatteryBanks;

    #[test]
    fn validate_safe() {
        const INPUT: &str = "987654321111111
811111111111119
234234234234278
818181911112111
";

        let banks = BatteryBanks::from_str(INPUT).unwrap();

        assert_eq!(banks.banks[0].max_joltage(2), 98);
        assert_eq!(banks.banks[1].max_joltage(2), 89);
        assert_eq!(banks.banks[2].max_joltage(2), 78);
        assert_eq!(banks.banks[3].max_joltage(2), 92);

        assert_eq!(banks.max_joltage(2), 357);
    }

    #[test]
    fn validate() {
        const INPUT: &str = "987654321111111
811111111111119
234234234234278
818181911112111
";

        let banks = BatteryBanks::from_str(INPUT).unwrap();

        assert_eq!(banks.banks[0].max_joltage(12), 987654321111);
        assert_eq!(banks.banks[1].max_joltage(12), 811111111119);
        assert_eq!(banks.banks[2].max_joltage(12), 434234234278);
        assert_eq!(banks.banks[3].max_joltage(12), 888911112111);

        assert_eq!(banks.max_joltage(12), 3121910778619);
    }
}
